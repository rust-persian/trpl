use axum::{
    Form,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use crate::{
    auth::{self, MAX_PASSWORD_LEN},
    error::AppError,
    queries,
    state::AppState,
    views::{self, Denial},
};

#[derive(Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

/// The normal login page: only "Login with GitHub".
pub async fn page(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    // Already logged in: go to the same place as right after a login.
    if let Some(user) = auth::current_user(&state.db, &headers).await? {
        // A blocked user must log out first: show the page with that button.
        if user.role == queries::ROLE_BLOCKED {
            return Ok(auth::forbidden(Denial::Blocked));
        }

        let target = if queries::is_staff(&user.role) {
            "/admin"
        } else {
            "/"
        };

        return Ok(Redirect::to(target).into_response());
    }

    Ok(views::login(None).into_response())
}

/// The emergency page of the owner. It exists only when
/// `ALLOW_PASSWORD_LOGIN=true`; otherwise it is a plain 404.
pub async fn emergency_page(State(state): State<AppState>) -> Result<Response, AppError> {
    if !state.password_login {
        return Err(AppError::NotFound);
    }

    Ok(views::emergency_login(None).into_response())
}

fn login_failed() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        views::emergency_login(Some("ایمیل یا رمز عبور درست نیست.")),
    )
        .into_response()
}

pub async fn submit(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    if !state.password_login {
        return Err(AppError::NotFound);
    }

    let email = form.email.trim().to_lowercase();

    // Absurdly long input is rejected before any work is done.
    if email.len() > 254 || form.password.len() > MAX_PASSWORD_LEN {
        return Ok(login_failed());
    }

    if state.login_limiter.is_blocked(&email).await {
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            views::emergency_login(Some(
                "تلاش‌های ناموفق زیاد بود. چند دقیقه بعد دوباره تلاش کنید.",
            )),
        )
            .into_response());
    }

    let user = queries::user_by_email(&state.db, &email).await?;

    // Always verify a hash, even for an unknown email or for a user without
    // a password (see `auth::dummy_hash`).
    let hash = user
        .as_ref()
        .and_then(|user| user.password_hash.clone())
        .unwrap_or_else(|| auth::dummy_hash().to_string());
    let valid = auth::verify_password(form.password, hash).await;

    match user {
        Some(user) if valid && user.role == queries::ROLE_OWNER => {
            state.login_limiter.reset(&email).await;

            let token = auth::create_session(&state.db, user.id).await?;
            let mut response = Redirect::to("/admin").into_response();

            response.headers_mut().insert(
                header::SET_COOKIE,
                auth::session_cookie(&token, state.cookie_secure),
            );

            Ok(response)
        }
        _ => {
            state.login_limiter.record_failure(&email).await;

            Ok(login_failed())
        }
    }
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    // Ask before the session is gone: a blocked user logs out to use another
    // account, so send them straight to the login page.
    let blocked = auth::current_user(&state.db, &headers)
        .await?
        .is_some_and(|user| user.role == queries::ROLE_BLOCKED);
    let target = if blocked { auth::LOGIN_PATH } else { "/" };

    auth::destroy_session(&state.db, &headers).await?;

    let mut response = Redirect::to(target).into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, auth::clear_cookie(state.cookie_secure));

    Ok(response)
}
