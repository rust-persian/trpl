use std::collections::HashMap;

use axum::{
    Extension, Form,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use maud::Html;
use sea_orm::TransactionTrait;
use serde::Deserialize;
use similar::{ChangeTag, TextDiff};

use super::suggest::format_time;
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, DiffKind, DiffLine, FieldDiff, ProjectSuggestionRow},
};

/// Diffs are heavy, so the queue is shorter than the translation queue.
const PAGE_SIZE: u64 = 20;
const MAX_NOTE_BYTES: usize = 2_000;
/// A rewrite of a whole project would make a page of thousands of lines.
const MAX_DIFF_LINES: usize = 400;
/// The same limit as the project form.
const MAX_BODY_BYTES: usize = 200_000;

#[derive(Deserialize)]
pub struct ReviewQuery {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct ReviewForm {
    pub id: i32,
    #[serde(default)]
    pub note: String,
    /// Ticked when the reviewer knows the project changed after the suggestion.
    #[serde(default)]
    pub force: Option<String>,
    /// The project text in the box. The reviewer may have changed it.
    #[serde(default)]
    pub body: Option<String>,
}

fn error_message(code: &str) -> &'static str {
    match code {
        "done" => "این پیشنهاد قبلاً بررسی شده است.",
        "self" => "پیشنهاد خودتان را نمی‌توانید تأیید کنید.",
        "no_author" => "نویسنده‌ی این پیشنهاد حذف شده است؛ فقط رد کردن ممکن است.",
        "outdated" => {
            "پروژه بعد از ارسال این پیشنهاد تغییر کرده است. تفاوت‌ها را ببینید \
             و اگر می‌خواهید جایگزین شود، تیک تأیید را بزنید."
        }
        "empty" => "متن پروژه نمی‌تواند خالی باشد.",
        "too_long" => "متن پروژه بیش از حد طولانی است.",
        "too_complex" => "ساختار متن بیش از حد پیچیده است (تودرتویی یا لینک‌های زیاد).",
        "need_note" => "برای رد کردن، دلیل را در یادداشت بنویسید.",
        "note_long" => "یادداشت بیش از حد طولانی است.",
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
}

fn redirect_with_error(code: &str) -> Response {
    Redirect::to(&format!("/admin/project-suggestions?error={code}")).into_response()
}

fn back_to_list() -> Response {
    Redirect::to("/admin/project-suggestions").into_response()
}

/// An empty note is `None`.
fn clean_note(raw: &str) -> Option<String> {
    let note = raw.trim();

    (!note.is_empty()).then(|| note.to_string())
}

/// The line diff of one field, with 3 lines of context around every change.
/// `None` when the field did not change.
fn field_diff(label: &'static str, old: &str, new: &str) -> Option<FieldDiff> {
    if old == new {
        return None;
    }

    let diff = TextDiff::from_lines(old, new);
    let mut lines: Vec<DiffLine> = Vec::new();

    for (index, group) in diff.grouped_ops(3).iter().enumerate() {
        if index > 0 {
            lines.push(DiffLine {
                kind: DiffKind::Gap,
                text: String::new(),
            });
        }

        for op in group {
            for change in diff.iter_changes(op) {
                let kind = match change.tag() {
                    ChangeTag::Equal => DiffKind::Same,
                    ChangeTag::Delete => DiffKind::Removed,
                    ChangeTag::Insert => DiffKind::Added,
                };

                lines.push(DiffLine {
                    kind,
                    text: change.value().trim_end_matches('\n').to_string(),
                });
            }
        }
    }

    if lines.len() > MAX_DIFF_LINES {
        let more = lines.len() - MAX_DIFF_LINES;

        lines.truncate(MAX_DIFF_LINES);
        lines.push(DiffLine {
            kind: DiffKind::Gap,
            text: format!("{more} خط دیگر نمایش داده نمی‌شود"),
        });
    }

    Some(FieldDiff { label, lines })
}

// ---------- the queue ----------

pub async fn list(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<ReviewQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    // id -> (display name, GitHub login)
    let names: HashMap<i32, (String, Option<String>)> = queries::list_users(db)
        .await?
        .into_iter()
        .map(|user| {
            let name = queries::display_name(&user);

            (user.id, (name, user.github_login))
        })
        .collect();

    let mut rows = Vec::new();

    for item in queries::pending_project_suggestions(db, PAGE_SIZE).await? {
        let Some(project) = queries::project_by_id(db, item.project_id).await? else {
            continue;
        };

        let author = item.author_id.and_then(|id| names.get(&id));

        let approve_block = if author.is_none() {
            Some("نویسنده‌ی این پیشنهاد حذف شده است.")
        } else if item.author_id == Some(me.id) {
            Some("پیشنهاد خودتان را نمی‌توانید تأیید کنید.")
        } else {
            None
        };

        let mut diffs = Vec::new();
        diffs.extend(field_diff("عنوان", &project.title, &item.title));
        diffs.extend(field_diff("خلاصه", &project.summary, &item.summary));
        diffs.extend(field_diff("سطح", &project.difficulty, &item.difficulty));
        diffs.extend(field_diff(
            "پیش‌نیازها",
            &project.prerequisites,
            &item.prerequisites,
        ));
        diffs.extend(field_diff("Crate ها", &project.crates, &item.crates));
        diffs.extend(field_diff("متن پروژه", &project.body, &item.body));

        rows.push(ProjectSuggestionRow {
            id: item.id,
            author: author.map_or_else(|| "—".to_string(), |(name, _)| name.clone()),
            author_login: author.and_then(|(_, login)| login.clone()),
            when: format_time(&item.created_at),
            project_title: project.title,
            project_slug: project.slug,
            outdated: project.updated_at > item.created_at,
            diffs,
            approve_block,
            body: item.body,
        });
    }

    let error = query.error.as_deref().map(error_message);

    Ok(views::review_project_suggestions(&rows, error))
}

// ---------- the decision ----------

pub async fn approve(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<ReviewForm>,
) -> Result<Response, AppError> {
    let note = clean_note(&form.note);

    if note
        .as_ref()
        .is_some_and(|text| text.len() > MAX_NOTE_BYTES)
    {
        return Ok(redirect_with_error("note_long"));
    }

    // The project text in the box. When the reviewer changed it, the changed
    // text is what goes live. (A browser sends new lines as \r\n.)
    let typed = match form.body.as_deref().map(str::trim) {
        Some("") => return Ok(redirect_with_error("empty")),
        Some(text) if text.len() > MAX_BODY_BYTES => {
            return Ok(redirect_with_error("too_long"));
        }
        Some(text) if book_core::is_too_complex(text) => {
            return Ok(redirect_with_error("too_complex"));
        }
        Some(text) => Some(text.replace("\r\n", "\n")),
        None => None,
    };

    // One unit: the project, the decision and the log line are saved
    // together, or nothing is saved (a `return` before `commit` rolls back).
    let txn = state.db.begin().await?;

    let Some(item) = queries::lock_project_suggestion(&txn, form.id).await? else {
        return Ok(back_to_list());
    };

    if item.status != queries::SUGGESTION_PENDING {
        return Ok(redirect_with_error("done"));
    }

    let Some(author_id) = item.author_id else {
        return Ok(redirect_with_error("no_author"));
    };

    if author_id == me.id {
        return Ok(redirect_with_error("self"));
    }

    let Some(project) = queries::project_by_id(&state.db, item.project_id).await? else {
        return Ok(back_to_list());
    };

    // The project was edited after this suggestion was written: replacing it
    // would silently erase that work. The reviewer must say they know.
    if project.updated_at > item.created_at && form.force.is_none() {
        return Ok(redirect_with_error("outdated"));
    }

    // Changed by the reviewer? Then the contributor's text is kept aside
    // and the changed text becomes the suggestion.
    let current = item.body.replace("\r\n", "\n");
    let changed = typed.filter(|text| text.as_str() != current.trim());

    let item = match changed {
        Some(text) => queries::edit_project_suggestion(&txn, item, text).await?,
        None => item,
    };

    let author = queries::user_by_id(&state.db, author_id)
        .await?
        .map(|user| queries::display_name(&user))
        .unwrap_or_else(|| "—".to_string());

    let edited = if item.original_body.is_some() {
        " (edited)"
    } else {
        ""
    };
    let detail = format!("{author}: {}{edited}", project.slug);

    queries::apply_project_suggestion(&txn, &item).await?;
    queries::review_project_suggestion(&txn, item, queries::SUGGESTION_APPROVED, me.id, note)
        .await?;
    queries::log_action(
        &txn,
        Some(me.id),
        "project_suggestion.approved",
        "project_suggestion",
        &form.id.to_string(),
        &detail,
    )
    .await?;

    txn.commit().await?;

    // The project text changed: drop every cached page.
    state.content_changed();

    Ok(back_to_list())
}

pub async fn reject(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<ReviewForm>,
) -> Result<Response, AppError> {
    let Some(note) = clean_note(&form.note) else {
        return Ok(redirect_with_error("need_note"));
    };

    if note.len() > MAX_NOTE_BYTES {
        return Ok(redirect_with_error("note_long"));
    }

    let txn = state.db.begin().await?;

    let Some(item) = queries::lock_project_suggestion(&txn, form.id).await? else {
        return Ok(back_to_list());
    };

    if item.status != queries::SUGGESTION_PENDING {
        return Ok(redirect_with_error("done"));
    }

    let author = match item.author_id {
        Some(id) => queries::user_by_id(&state.db, id)
            .await?
            .map(|user| queries::display_name(&user)),
        None => None,
    }
    .unwrap_or_else(|| "—".to_string());

    let slug = queries::project_by_id(&state.db, item.project_id)
        .await?
        .map_or_else(|| "—".to_string(), |project| project.slug);

    let detail = format!("{author}: {slug}");

    queries::review_project_suggestion(&txn, item, queries::SUGGESTION_REJECTED, me.id, Some(note))
        .await?;
    queries::log_action(
        &txn,
        Some(me.id),
        "project_suggestion.rejected",
        "project_suggestion",
        &form.id.to_string(),
        &detail,
    )
    .await?;

    txn.commit().await?;

    Ok(back_to_list())
}
