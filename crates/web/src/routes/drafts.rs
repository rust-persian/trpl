use axum::{
    Extension, Form,
    extract::State,
    response::{IntoResponse, Redirect, Response},
};
use maud::Html;
use serde::Deserialize;

use super::text::{index_position, page_href, translate_url};
use crate::{
    auth::CurrentUser,
    error::AppError,
    queries,
    state::AppState,
    views::{self, DraftRow},
};

/// The drafts page is the only non-chapter page the translation forms may return to.
pub const DRAFTS_PATH: &str = "/admin/drafts";

#[derive(Deserialize)]
pub struct ReviewForm {
    pub hash: String,
}

pub async fn list(State(state): State<AppState>) -> Result<Html, AppError> {
    let rows: Vec<DraftRow> = queries::draft_translations(&state.db)
        .await?
        .into_iter()
        .map(|item| {
            let chapter_href = page_href(&item.file_name);
            let (_, label) = index_position(&item.file_name);
            let edit_href = translate_url("edit", &item.hash, DRAFTS_PATH);

            DraftRow {
                hash: item.hash,
                body: item.body,
                source: item.source,
                label,
                chapter_href,
                edit_href,
            }
        })
        .collect();

    Ok(views::drafts(&rows))
}

/// "Reviewed": the translation leaves the draft state, and the person who
/// clicked is recorded, so it goes to the repository.
pub async fn review(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
    Form(form): Form<ReviewForm>,
) -> Result<Response, AppError> {
    queries::set_status_as_staff(&state.db, me.id, &form.hash, queries::STATUS_REVIEWED).await?;
    state.pages.invalidate_all();

    Ok(Redirect::to(DRAFTS_PATH).into_response())
}
