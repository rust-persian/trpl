use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

use super::session::current_admin;
use crate::state::AppState;

/// Put into the request extensions by `require_admin`,
/// so admin handlers know who is logged in.
#[derive(Clone)]
pub struct CurrentUser {
    pub id: i32,
    /// What to show on the page: `@github-login`, or the email.
    pub name: String,
}

/// Middleware for the admin routes: no admin session -> login page.
pub async fn require_admin(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    match current_admin(&state.db, request.headers()).await {
        Ok(Some(user)) => {
            let name = match (&user.github_login, &user.email) {
                (Some(login), _) => format!("@{login}"),
                (None, Some(email)) => email.clone(),
                (None, None) => format!("#{}", user.id),
            };

            request
                .extensions_mut()
                .insert(CurrentUser { id: user.id, name });

            next.run(request).await
        }
        Ok(None) => Redirect::to("/admin/login").into_response(),
        Err(e) => e.into_response(),
    }
}
