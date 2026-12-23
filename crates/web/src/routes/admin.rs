use axum::{Extension, extract::State};
use maud::Html;

use crate::{auth::CurrentUser, error::AppError, queries, state::AppState, views};

pub async fn dashboard(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
) -> Result<Html, AppError> {
    let draft_count = queries::draft_translations(&state.db).await?.len();
    let pending_count = queries::count_pending(&state.db).await?;

    Ok(views::admin_dashboard(
        &me.name,
        draft_count,
        pending_count,
        me.is_owner,
    ))
}
