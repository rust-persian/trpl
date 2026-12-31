use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use entity::users;

use super::{LOGIN_PATH, session::current_user};
use crate::{queries, state::AppState, views::Denial};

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

/// The one guard behind the three middlewares below. It keeps the two
/// questions apart:
/// 1. Who are you? Nobody (no session) -> the login page.
/// 2. May you see this page? A blocked user, or `deny` says no -> 403.
///    These users are logged in, so they are never sent to the login page.
async fn guard(
    state: AppState,
    mut request: Request,
    next: Next,
    deny: fn(&CurrentUser) -> Option<Denial>,
) -> Response {
    match current_user(&state.db, request.headers()).await {
        Ok(Some(user)) if user.role == queries::ROLE_BLOCKED => forbidden(Denial::Blocked),
        Ok(Some(user)) => {
            let user = current_user_of(&user);

            if let Some(denial) = deny(&user) {
                return forbidden(denial);
            }

            request.extensions_mut().insert(user);

            next.run(request).await
        }
        Ok(None) => Redirect::to(LOGIN_PATH).into_response(),
        Err(e) => e.into_response(),
    }
}

/// A plain 403. `routes/error_pages.rs` turns it into the designed page and
/// reads `denial` to choose the text.
pub fn forbidden(denial: Denial) -> Response {
    let mut response = (StatusCode::FORBIDDEN, "اجازه‌ی دسترسی ندارید.").into_response();
    response.extensions_mut().insert(denial);

    response
}

/// Middleware for the admin routes: only staff (the owner or an admin) pass.
pub async fn require_admin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    guard(state, request, next, |user| {
        (!user.is_staff).then_some(Denial::StaffOnly)
    })
    .await
}

/// Like `require_admin`, but only the owner passes.
pub async fn require_owner(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    guard(state, request, next, |user| {
        (!user.is_owner).then_some(Denial::OwnerOnly)
    })
    .await
}

/// For the pages of contributors: any logged-in user who is not blocked.
pub async fn require_member(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    guard(state, request, next, |_| None).await
}
