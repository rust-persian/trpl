use axum::{Extension, extract::State};
use maud::Markup;

use crate::{auth::CurrentUser, error::AppError, queries, state::AppState, views};

pub async fn dashboard(
    State(state): State<AppState>,
    Extension(me): Extension<CurrentUser>,
) -> Result<Markup, AppError> {
    let draft_count = queries::draft_translations(&state.db).await?.len();

    Ok(views::admin_dashboard(&me.email, draft_count))
}
