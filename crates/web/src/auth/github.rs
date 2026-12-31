//! Login with GitHub (the OAuth "web application flow").
//!
//! We ask for NO scope. GitHub then tells us only the public profile
//! (the numeric id and the login name): never an email. The access token is
//! thrown away right after the profile is read.

use anyhow::Context;
use axum::http::{HeaderMap, HeaderValue, header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{config::GithubConfig, error::AppError};

const STATE_COOKIE: &str = "oauth_state";
const STATE_MINUTES: i64 = 10;

/// Who GitHub says the visitor is.
pub struct GithubIdentity {
    pub id: i64,
    pub login: String,
}

/// A random, single-use value. It goes into a cookie and into the GitHub URL;
/// the callback is accepted only when both are the same, which proves that the
/// browser that comes back is the browser that started the login.
pub fn new_state() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

pub fn authorize_url(github: &GithubConfig, state: &str) -> String {
    format!(
        // `select_account`: GitHub asks which account, instead of silently
        // using the one that is already signed in.
        "https://github.com/login/oauth/authorize?client_id={}&redirect_uri={}&state={}&prompt=select_account",
        urlencoding::encode(&github.client_id),
        urlencoding::encode(&github.redirect_uri),
        urlencoding::encode(state),
    )
}

/// The cookie lives only under `/auth`, only for a few minutes.
pub fn state_cookie(state: &str, secure: bool) -> HeaderValue {
    let max_age = STATE_MINUTES * 60;
    let mut cookie =
        format!("{STATE_COOKIE}={state}; HttpOnly; SameSite=Lax; Path=/auth; Max-Age={max_age}");

    if secure {
        cookie.push_str("; Secure");
    }

    HeaderValue::from_str(&cookie).expect("cookie is plain ASCII")
}

pub fn clear_state_cookie(secure: bool) -> HeaderValue {
    let mut cookie = format!("{STATE_COOKIE}=; HttpOnly; SameSite=Lax; Path=/auth; Max-Age=0");

    if secure {
        cookie.push_str("; Secure");
    }

    HeaderValue::from_str(&cookie).expect("cookie is plain ASCII")
}

/// Reads the state cookie out of the `Cookie` header(s).
pub fn state_from_cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;

            (name == STATE_COOKIE).then(|| value.to_string())
        })
}

#[derive(Serialize)]
struct TokenRequest<'a> {
    client_id: &'a str,
    client_secret: &'a str,
    code: &'a str,
    redirect_uri: &'a str,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct GithubUser {
    id: i64,
    login: String,
}

/// Trades the one-time `code` for a token, reads the public profile with it,
/// and returns who the visitor is.
pub async fn fetch_identity(
    http: &reqwest::Client,
    github: &GithubConfig,
    code: &str,
) -> Result<GithubIdentity, AppError> {
    let token: TokenResponse = http
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .json(&TokenRequest {
            client_id: &github.client_id,
            client_secret: &github.client_secret,
            code,
            redirect_uri: &github.redirect_uri,
        })
        .send()
        .await
        .context("the request for the GitHub token failed")?
        .error_for_status()
        .context("GitHub refused the token request")?
        .json()
        .await
        .context("the GitHub token answer is not valid JSON")?;

    let Some(access_token) = token.access_token else {
        return Err(AppError::Internal(anyhow::anyhow!(
            "GitHub gave no access token (error: {:?})",
            token.error
        )));
    };

    let user: GithubUser = http
        .get("https://api.github.com/user")
        .header("Accept", "application/vnd.github+json")
        .bearer_auth(access_token)
        .send()
        .await
        .context("the request for the GitHub profile failed")?
        .error_for_status()
        .context("GitHub refused the profile request")?
        .json()
        .await
        .context("the GitHub profile answer is not valid JSON")?;

    Ok(GithubIdentity {
        id: user.id,
        login: user.login,
    })
}
