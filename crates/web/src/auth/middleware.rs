use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use entity::users;

use super::session::{current_admin, current_member};
use crate::{queries, state::AppState};

/// Put into the request extensions by `require_admin` / `require_owner` /
/// `require_member`, so handlers know who is logged in.
#[derive(Clone)]
pub struct CurrentUser {
    pub id: i32,
    /// What to show on the page: `@github-login`, or the email.
    pub name: String,
    /// Only the owner may manage users and roles.
    pub is_owner: bool,
    /// Owner or admin.
    pub is_staff: bool,
}

fn current_user_of(user: &users::Model) -> CurrentUser {
    CurrentUser {
        id: user.id,
        name: queries::display_name(user),
        is_owner: user.role == queries::ROLE_OWNER,
        is_staff: queries::is_staff(&user.role),
    }
}

/// Middleware for the admin routes: no staff session -> login page.
pub async fn require_admin(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    match current_admin(&state.db, request.headers()).await {
        Ok(Some(user)) => {
            request.extensions_mut().insert(current_user_of(&user));

            next.run(request).await
        }
        Ok(None) => Redirect::to("/admin/login").into_response(),
        Err(e) => e.into_response(),
    }
}

/// Like `require_admin`, but only the owner passes.
/// An admin who is not the owner is sent back to the panel.
pub async fn require_owner(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    match current_admin(&state.db, request.headers()).await {
        Ok(Some(user)) if user.role == queries::ROLE_OWNER => {
            request.extensions_mut().insert(current_user_of(&user));

            next.run(request).await
        }
        Ok(Some(_)) => Redirect::to("/admin").into_response(),
        Ok(None) => Redirect::to("/admin/login").into_response(),
        Err(e) => e.into_response(),
    }
}

/// For the pages of contributors: any logged-in user who is not blocked.
pub async fn require_member(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    match current_member(&state.db, request.headers()).await {
        Ok(Some(user)) => {
            request.extensions_mut().insert(current_user_of(&user));

            next.run(request).await
        }
        Ok(None) => Redirect::to("/admin/login").into_response(),
        Err(e) => e.into_response(),
    }
}
