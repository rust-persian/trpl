use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use crate::{auth, error::AppError, queries, state::AppState, views};

#[derive(Deserialize)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

/// Step 1: remember a random `state` in a cookie, then send the visitor to GitHub.
pub async fn start(State(state): State<AppState>) -> Result<Response, AppError> {
    let Some(github) = &state.github else {
        return Err(AppError::NotFound);
    };

    let token = auth::new_state();
    let mut response = Redirect::to(&auth::authorize_url(github, &token)).into_response();

    response.headers_mut().insert(
        header::SET_COOKIE,
        auth::state_cookie(&token, state.cookie_secure),
    );

    Ok(response)
}

/// The login page again, with a message, and the state cookie removed.
fn refused(status: StatusCode, message: &str, secure: bool) -> Response {
    let mut response = (status, views::login(Some(message))).into_response();

    response
        .headers_mut()
        .append(header::SET_COOKIE, auth::clear_state_cookie(secure));

    response
}

/// Step 2: GitHub sends the visitor back here with a one-time `code`.
pub async fn callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Result<Response, AppError> {
    let Some(github) = &state.github else {
        return Err(AppError::NotFound);
    };

    let secure = state.cookie_secure;

    // The `state` in the address must be the one in our cookie.
    let expected = auth::state_from_cookie(&headers);

    if expected.is_none() || expected != query.state {
        return Ok(refused(
            StatusCode::BAD_REQUEST,
            "درخواست ورود نامعتبر یا منقضی بود. دوباره تلاش کنید.",
            secure,
        ));
    }

    if query.error.is_some() {
        return Ok(refused(
            StatusCode::BAD_REQUEST,
            "ورود با GitHub لغو شد.",
            secure,
        ));
    }

    let Some(code) = query.code else {
        return Ok(refused(
            StatusCode::BAD_REQUEST,
            "ورود با GitHub انجام نشد.",
            secure,
        ));
    };

    let identity = auth::fetch_identity(&state.http, github, &code).await?;

    let user =
        queries::sign_in_github_user(&state.db, identity.id, &identity.login, github.owner_id)
            .await?;

    // A blocked user gets a session too: it gives no access (every guard
    // checks the role), but the login page can show why, with a logout button.
    let token = auth::create_session(&state.db, user.id).await?;
    let target = if user.role == queries::ROLE_BLOCKED {
        auth::LOGIN_PATH
    } else if queries::is_staff(&user.role) {
        "/admin"
    } else {
        "/"
    };

    let mut response = Redirect::to(target).into_response();
    let response_headers = response.headers_mut();

    response_headers.append(header::SET_COOKIE, auth::session_cookie(&token, secure));
    response_headers.append(header::SET_COOKIE, auth::clear_state_cookie(secure));

    Ok(response)
}
