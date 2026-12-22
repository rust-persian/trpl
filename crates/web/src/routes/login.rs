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
    views,
};

#[derive(Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

pub async fn page(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    if auth::current_admin(&state.db, &headers).await?.is_some() {
        return Ok(Redirect::to("/admin").into_response());
    }

    Ok(views::login(None).into_response())
}

fn login_failed() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        views::login(Some("ایمیل یا رمز عبور درست نیست.")),
    )
        .into_response()
}

pub async fn submit(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    let email = form.email.trim().to_lowercase();

    // Absurdly long input is rejected before any work is done.
    if email.len() > 254 || form.password.len() > MAX_PASSWORD_LEN {
        return Ok(login_failed());
    }

    if state.login_limiter.is_blocked(&email).await {
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            views::login(Some(
                "تلاش‌های ناموفق زیاد بود. چند دقیقه بعد دوباره تلاش کنید.",
            )),
        )
            .into_response());
    }

    let user = queries::user_by_email(&state.db, &email).await?;

    // Always verify a hash, even for an unknown email (see `auth::dummy_hash`).
    let hash = match &user {
        Some(user) => user.password_hash.clone(),
        None => auth::dummy_hash().to_string(),
    };
    let valid = auth::verify_password(form.password, hash).await;

    match user {
        Some(user) if valid && queries::is_staff(&user.role) => {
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
    auth::destroy_session(&state.db, &headers).await?;

    let mut response = Redirect::to("/").into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, auth::clear_cookie(state.cookie_secure));

    Ok(response)
}
