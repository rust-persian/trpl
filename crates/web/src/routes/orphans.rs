use axum::{
    Form,
    extract::State,
    response::{IntoResponse, Redirect, Response},
};
use maud::Markup;
use serde::Deserialize;

use crate::{error::AppError, queries, state::AppState, views};

#[derive(Deserialize)]
pub struct OrphanDeleteForm {
    pub hash: String,
}

pub async fn list(State(state): State<AppState>) -> Result<Markup, AppError> {
    let orphans = queries::orphan_translations(&state.db).await?;

    Ok(views::orphans(&orphans))
}

pub async fn delete(
    State(state): State<AppState>,
    Form(form): Form<OrphanDeleteForm>,
) -> Result<Response, AppError> {
    let db = &state.db;

    // Safety check: never delete a translation that is still in use.
    if queries::block_by_hash(db, &form.hash).await?.is_none() {
        queries::delete_translation(db, &form.hash).await?;
    }

    Ok(Redirect::to("/admin/orphans").into_response())
}

pub async fn delete_all(State(state): State<AppState>) -> Result<Response, AppError> {
    let db = &state.db;

    // The orphan list is computed again here, on the server, so only
    // translations that are really unused can be deleted.
    let hashes: Vec<String> = queries::orphan_translations(db)
        .await?
        .into_iter()
        .map(|orphan| orphan.hash)
        .collect();

    queries::delete_translations(db, hashes).await?;

    Ok(Redirect::to("/admin/orphans").into_response())
}
