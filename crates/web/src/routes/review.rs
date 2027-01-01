use std::collections::HashMap;

use axum::{
    Extension, Form,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use book_core::BlockKind;
use maud::Html;
use sea_orm::TransactionTrait;
use serde::Deserialize;

use super::{suggest::format_time, translate::clean_body};
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, SuggestionRow},
};

/// The queue shows at most this many suggestions at once.
const PAGE_SIZE: u64 = 50;
const MAX_NOTE_BYTES: usize = 2_000;

#[derive(Deserialize)]
pub struct ReviewQuery {
    pub error: Option<String>,
}

#[derive(Deserialize)]
pub struct ReviewForm {
    pub id: i32,
    #[serde(default)]
    pub note: String,
    /// The text in the box. The reviewer may have changed it.
    #[serde(default)]
    pub body: Option<String>,
}

fn error_message(code: &str) -> &'static str {
    match code {
        "done" => "این پیشنهاد قبلاً بررسی شده است.",
        "self" => "پیشنهاد خودتان را نمی‌توانید تأیید کنید.",
        "stale" => "این بخش در نسخه‌ی فعلی کتاب تغییر کرده است؛ فقط رد کردن ممکن است.",
        "no_author" => "نویسنده‌ی این پیشنهاد حذف شده است؛ فقط رد کردن ممکن است.",
        "empty" => "متن ترجمه نمی‌تواند خالی باشد.",
        "too_long" => "متن ترجمه بیش از حد طولانی است.",
        "marker" => "متن نباید عبارت <!-- block داشته باشد.",
        "too_complex" => "ساختار متن بیش از حد پیچیده است (تودرتویی یا لینک‌های زیاد).",
        "need_note" => "برای رد کردن، دلیل را در یادداشت بنویسید.",
        "note_long" => "یادداشت بیش از حد طولانی است.",
        _ => "خطایی رخ داد. لطفاً دوباره تلاش کنید.",
    }
}

fn redirect_with_error(code: &str) -> Response {
    Redirect::to(&format!("/admin/suggestions?error={code}")).into_response()
}

fn back_to_list() -> Response {
    Redirect::to("/admin/suggestions").into_response()
}

/// An empty note is `None`.
fn clean_note(raw: &str) -> Option<String> {
    let note = raw.trim();

    (!note.is_empty()).then(|| note.to_string())
}

/// A short, safe label of a block for the log (the start of its hash).
fn short_hash(hash: &str) -> &str {
    hash.get(..8).unwrap_or(hash)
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

    let pending = queries::pending_suggestions(db, PAGE_SIZE).await?;
    let hashes: Vec<String> = pending.iter().map(|item| item.block_hash.clone()).collect();

    // Everything the rows need is loaded at once, not row by row.
    let blocks = queries::blocks_by_hashes(db, hashes.clone()).await?;
    let translations = queries::translations_for(db, hashes).await?;

    let mut rows = Vec::new();

    for item in pending {
        let source = blocks
            .get(&item.block_hash)
            .filter(|block| BlockKind::from_name(&block.kind).is_translatable())
            .map(|block| block.source.clone());

        let current = translations
            .get(&item.block_hash)
            .map(|(body, _status)| body.clone());

        let author = item.author_id.and_then(|id| names.get(&id));

        let approve_block = if author.is_none() {
            Some("نویسنده‌ی این پیشنهاد حذف شده است.")
        } else if item.author_id == Some(me.id) {
            Some("پیشنهاد خودتان را نمی‌توانید تأیید کنید.")
        } else if source.is_none() {
            Some("این بخش در نسخه‌ی فعلی کتاب تغییر کرده است.")
        } else {
            None
        };

        rows.push(SuggestionRow {
            id: item.id,
            author: author.map_or_else(|| "—".to_string(), |(name, _)| name.clone()),
            author_login: author.and_then(|(_, login)| login.clone()),
            when: format_time(&item.created_at),
            source,
            current,
            body: item.body,
            approve_block,
        });
    }

    let error = query.error.as_deref().map(error_message);

    Ok(views::review_suggestions(&rows, error))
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

    // The text in the box. When the reviewer changed it, the changed text is
    // what goes into the book. (A browser sends new lines as \r\n.)
    let typed = match form.body.as_deref().map(clean_body) {
        Some(Ok(text)) => Some(text.replace("\r\n", "\n")),
        Some(Err(code)) => return Ok(redirect_with_error(code)),
        None => None,
    };

    // Everything below is one unit: the book text, the decision and the log
    // line are saved together, or nothing is saved (a `return` before
    // `commit` drops the transaction, which rolls it back).
    let txn = state.db.begin().await?;

    let Some(item) = queries::lock_suggestion(&txn, form.id).await? else {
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

    let translatable = queries::block_by_hash(&state.db, &item.block_hash)
        .await?
        .is_some_and(|block| BlockKind::from_name(&block.kind).is_translatable());

    if !translatable {
        return Ok(redirect_with_error("stale"));
    }

    // Changed by the reviewer? Then the contributor's text is kept aside
    // and the changed text becomes the suggestion.
    let current = item.body.replace("\r\n", "\n");
    let changed = typed.filter(|text| text.as_str() != current.trim());

    let item = match changed {
        Some(text) => queries::edit_suggestion(&txn, item, text).await?,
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
    let detail = format!("{author}: {}{edited}", short_hash(&item.block_hash));
    let hash = item.block_hash.clone();
    let body = item.body.clone();

    queries::apply_translation(&txn, &hash, &body).await?;
    queries::review_suggestion(&txn, item, queries::SUGGESTION_APPROVED, me.id, note).await?;
    queries::log_action(
        &txn,
        Some(me.id),
        "suggestion.approved",
        "translation_suggestion",
        &form.id.to_string(),
        &detail,
    )
    .await?;

    txn.commit().await?;

    // The book text changed: drop every cached page.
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

    let Some(item) = queries::lock_suggestion(&txn, form.id).await? else {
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

    let detail = format!("{author}: {}", short_hash(&item.block_hash));

    queries::review_suggestion(&txn, item, queries::SUGGESTION_REJECTED, me.id, Some(note)).await?;
    queries::log_action(
        &txn,
        Some(me.id),
        "suggestion.rejected",
        "translation_suggestion",
        &form.id.to_string(),
        &detail,
    )
    .await?;

    txn.commit().await?;

    Ok(back_to_list())
}
