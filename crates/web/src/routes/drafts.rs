use axum::{
    Extension, Form,
    extract::{Query, State},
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
    views::{self, DraftList, DraftRow},
};

/// The drafts page is the only non-chapter page the translation forms may return to.
pub const DRAFTS_PATH: &str = "/admin/drafts";

/// Drafts on one page of the list.
const PER_PAGE: usize = 25;

#[derive(Deserialize)]
pub struct ListQuery {
    pub page: Option<usize>,
}

#[derive(Deserialize)]
pub struct ReviewForm {
    pub hash: String,
    /// The list page the button was on.
    pub page: Option<usize>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Html, AppError> {
    let found = queries::draft_page(&state.db, query.page.unwrap_or(1), PER_PAGE).await?;

    let rows: Vec<DraftRow> = found
        .items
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

    Ok(views::drafts(&DraftList {
        rows,
        total: found.total,
        page: found.page,
        total_pages: found.total_pages,
    }))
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

    // Back to the same page of the list. `page` is a number, so it is safe here.
    let target = format!("{DRAFTS_PATH}?page={}", form.page.unwrap_or(1));

    Ok(Redirect::to(&target).into_response())
}
