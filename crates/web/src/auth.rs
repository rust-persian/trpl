use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, header},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use entity::{sessions, users};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{error::AppError, state::AppState};

const SESSION_COOKIE: &str = "session";
const SESSION_DAYS: i64 = 14;

/// Put into the request extensions by `require_admin`,
/// so admin handlers know who is logged in.
#[derive(Clone)]
pub struct CurrentUser {
    pub id: i32,
    pub email: String,
}

// ---------- passwords ----------

pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("failed to hash password: {e}"))?;

    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| hash_password("dummy-password-for-timing").unwrap_or_default());

/// A valid hash of a password nobody knows. The login handler verifies
/// against it when the email does not exist, so that "unknown email" and
/// "wrong password" take the same time.
pub fn dummy_hash() -> &'static str {
    DUMMY_HASH.as_str()
}

// ---------- sessions ----------

fn hash_token(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Creates a session and returns the raw token (it goes to the cookie;
/// the database only keeps its SHA-256).
pub async fn create_session(db: &DatabaseConnection, user_id: i32) -> Result<String, AppError> {
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let expires_at = (chrono::Utc::now() + chrono::Duration::days(SESSION_DAYS)).fixed_offset();

    sessions::ActiveModel {
        token_hash: Set(hash_token(&token)),
        user_id: Set(user_id),
        expires_at: Set(expires_at),
        ..Default::default()
    }
    .insert(db)
    .await?;

    Ok(token)
}

pub async fn destroy_session(db: &DatabaseConnection, headers: &HeaderMap) -> Result<(), AppError> {
    if let Some(token) = session_token(headers) {
        sessions::Entity::delete_many()
            .filter(sessions::Column::TokenHash.eq(hash_token(&token)))
            .exec(db)
            .await?;
    }

    Ok(())
}

/// Reads our cookie out of the `Cookie` header(s).
fn session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;

            (name == SESSION_COOKIE).then(|| value.to_string())
        })
}

pub fn session_cookie(token: &str, secure: bool) -> HeaderValue {
    let max_age = SESSION_DAYS * 24 * 60 * 60;
    let mut cookie =
        format!("{SESSION_COOKIE}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}");

    if secure {
        cookie.push_str("; Secure");
    }

    HeaderValue::from_str(&cookie).expect("cookie is plain ASCII")
}

pub fn clear_cookie(secure: bool) -> HeaderValue {
    let mut cookie = format!("{SESSION_COOKIE}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0");

    if secure {
        cookie.push_str("; Secure");
    }

    HeaderValue::from_str(&cookie).expect("cookie is plain ASCII")
}

// ---------- who is logged in? ----------

/// The logged-in user of this request, if any.
/// Without a cookie there is no database query at all.
pub async fn current_user(
    db: &DatabaseConnection,
    headers: &HeaderMap,
) -> Result<Option<users::Model>, AppError> {
    let Some(token) = session_token(headers) else {
        return Ok(None);
    };

    let session = sessions::Entity::find()
        .filter(sessions::Column::TokenHash.eq(hash_token(&token)))
        .one(db)
        .await?;

    let Some(session) = session else {
        return Ok(None);
    };

    if session.expires_at < chrono::Utc::now().fixed_offset() {
        return Ok(None);
    }

    Ok(users::Entity::find_by_id(session.user_id).one(db).await?)
}

/// Like `current_user`, but only returns admins.
pub async fn current_admin(
    db: &DatabaseConnection,
    headers: &HeaderMap,
) -> Result<Option<users::Model>, AppError> {
    Ok(current_user(db, headers)
        .await?
        .filter(|user| user.is_admin))
}

/// Middleware for the admin routes: no admin session -> login page.
pub async fn require_admin(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    match current_admin(&state.db, request.headers()).await {
        Ok(Some(user)) => {
            request.extensions_mut().insert(CurrentUser {
                id: user.id,
                email: user.email,
            });

            next.run(request).await
        }
        Ok(None) => Redirect::to("/admin/login").into_response(),
        Err(e) => e.into_response(),
    }
}
