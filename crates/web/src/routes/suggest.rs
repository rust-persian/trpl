use std::collections::HashMap;

use axum::{
    Extension, Form, Json,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use maud::Html;
use sea_orm::prelude::DateTimeWithTimeZone;
use serde::Deserialize;

use super::translate::{
    TranslateForm, TranslateQuery, clean_body, error_message, is_unique_violation,
    translatable_block, valid_back,
};
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, FormMode, MyProjectSuggestionRow, MySuggestionRow, Viewer},
};

/// How many suggestions one person may keep waiting at the same time.
const MAX_PENDING_PER_USER: u64 = 30;

#[derive(Deserialize)]
pub struct MineQuery {
    pub sent: Option<String>,
}

#[derive(Deserialize)]
pub struct WithdrawForm {
    pub id: i32,
}

pub(super) fn format_time(time: &DateTimeWithTimeZone) -> String {
    time.to_utc().format("%d/%m/%Y - %H:%M").to_string()
}

fn redirect_form_error(hash: &str, back: &str, code: &str) -> Response {
    let url = format!(
        "/suggest/translation?hash={}&back={}&error={}",
        urlencoding::encode(hash),
        urlencoding::encode(back),
        code,
    );

    Redirect::to(&url).into_response()
}

// ---------- the form ----------

pub async fn form_get(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<TranslateQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    let back = valid_back(db, &query.back).await?;
    let block = translatable_block(db, &query.hash).await?;
    let error = query.error.as_deref().map(error_message);

    // The box starts with: your own waiting suggestion, else the text that
    // is in the book now, else nothing.
    let body = match queries::pending_suggestion_of(db, me.id, &query.hash).await? {
        Some(own) => own.body,
        None => queries::translation_by_hash(db, &query.hash)
            .await?
            .map(|translation| translation.body)
            .unwrap_or_default(),
    };

    Ok(views::translate_form(
        FormMode::Suggest,
        &block.source,
        &body,
        &query.hash,
        &back,
        error,
        None,
    ))
}

pub async fn form_post(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<TranslateForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    let back = valid_back(db, &form.back).await?;

    translatable_block(db, &form.hash).await?;

    let body = match clean_body(&form.translate_box) {
        Ok(body) => body,
        Err(code) => return Ok(redirect_form_error(&form.hash, &back, code)),
    };

    // A suggestion equal to the text in the book changes nothing.
    let current = queries::translation_by_hash(db, &form.hash).await?;
    if current.is_some_and(|translation| translation.body.trim() == body) {
        return Ok(redirect_form_error(&form.hash, &back, "same"));
    }

    // Replacing your own waiting suggestion is always allowed; a new one
    // counts against the limit.
    let has_pending = queries::pending_suggestion_of(db, me.id, &form.hash)
        .await?
        .is_some();

    if !has_pending && queries::count_pending_of(db, me.id).await? >= MAX_PENDING_PER_USER {
        return Ok(redirect_form_error(&form.hash, &back, "too_many"));
    }

    match queries::save_suggestion(db, me.id, &form.hash, body.to_string()).await {
        Ok(_) => Ok(Redirect::to("/account/suggestions?sent=1").into_response()),
        // Two clicks at the same moment: the database caught the second one.
        Err(e) if is_unique_violation(&e) => {
            Ok(redirect_form_error(&form.hash, &back, "duplicate"))
        }
        Err(e) => Err(AppError::Internal(e)),
    }
}

// ---------- my waiting suggestions, for the chapter page ----------

/// The chapter page is cached once for all contributors, so it cannot say
/// which blocks are yours. `block-actions.js` asks here after loading.
pub async fn pending(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
) -> Result<Json<Vec<String>>, AppError> {
    Ok(Json(queries::pending_hashes_of(&state.db, me.id).await?))
}

// ---------- "my suggestions" ----------

pub async fn mine(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Query(query): Query<MineQuery>,
) -> Result<Html, AppError> {
    let db = &state.db;

    let names: HashMap<i32, String> = queries::list_users(db)
        .await?
        .iter()
        .map(|user| (user.id, queries::display_name(user)))
        .collect();

    let rows: Vec<MySuggestionRow> = queries::suggestions_of(db, me.id)
        .await?
        .into_iter()
        .map(|item| MySuggestionRow {
            id: item.id,
            preview: item.body.chars().take(80).collect(),
            created: format_time(&item.created_at),
            reviewed: item.reviewed_at.as_ref().map(format_time),
            reviewer: item.reviewer_id.and_then(|id| names.get(&id).cloned()),
            note: item.review_note,
            commit_sha: item.commit_sha,
            original: item.original_body,
            status: item.status,
            body: item.body,
        })
        .collect();

    let titles: HashMap<i32, String> = queries::list_projects(db)
        .await?
        .into_iter()
        .map(|project| (project.id, project.title))
        .collect();

    let project_rows: Vec<MyProjectSuggestionRow> = queries::project_suggestions_of(db, me.id)
        .await?
        .into_iter()
        .map(|item| MyProjectSuggestionRow {
            id: item.id,
            project_title: titles
                .get(&item.project_id)
                .cloned()
                .unwrap_or_else(|| "—".to_string()),
            created: format_time(&item.created_at),
            reviewed: item.reviewed_at.as_ref().map(format_time),
            reviewer: item.reviewer_id.and_then(|id| names.get(&id).cloned()),
            note: item.review_note,
            edited: item.original_body.is_some(),
            commit_sha: item.commit_sha,
            status: item.status,
        })
        .collect();

    Ok(views::my_suggestions(
        Viewer::of_user(me.is_staff),
        &rows,
        &project_rows,
        query.sent.is_some(),
    ))
}

pub async fn withdraw(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<WithdrawForm>,
) -> Result<Response, AppError> {
    queries::withdraw_suggestion(&state.db, me.id, form.id).await?;

    Ok(Redirect::to("/account/suggestions").into_response())
}

pub async fn withdraw_project(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<WithdrawForm>,
) -> Result<Response, AppError> {
    queries::withdraw_project_suggestion(&state.db, me.id, form.id).await?;

    Ok(Redirect::to("/account/suggestions").into_response())
}
