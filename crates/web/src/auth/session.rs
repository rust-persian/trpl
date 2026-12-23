use axum::http::{HeaderMap, HeaderValue, header};
use entity::{sessions, users};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{error::AppError, queries};

const SESSION_COOKIE: &str = "session";
const SESSION_DAYS: i64 = 14;

fn hash_token(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Creates a session and returns the raw token (it goes to the cookie;
/// the database only keeps its SHA-256).
/// Expired sessions are deleted here, so the table does not grow forever.
pub async fn create_session(db: &DatabaseConnection, user_id: i32) -> Result<String, AppError> {
    let now = chrono::Utc::now();

    sessions::Entity::delete_many()
        .filter(sessions::Column::ExpiresAt.lt(now.fixed_offset()))
        .exec(db)
        .await?;

    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let expires_at = (now + chrono::Duration::days(SESSION_DAYS)).fixed_offset();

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

/// The logged-in user of this request, if any.
/// Without a cookie there is no database query at all.
async fn current_user(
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

/// Like `current_user`, but only returns staff (the owner or an admin).
pub async fn current_admin(
    db: &DatabaseConnection,
    headers: &HeaderMap,
) -> Result<Option<users::Model>, AppError> {
    Ok(current_user(db, headers)
        .await?
        .filter(|user| queries::is_staff(&user.role)))
}

/// Any logged-in user who is not blocked: owner, admin or contributor.
pub async fn current_member(
    db: &DatabaseConnection,
    headers: &HeaderMap,
) -> Result<Option<users::Model>, AppError> {
    Ok(current_user(db, headers)
        .await?
        .filter(|user| user.role != queries::ROLE_BLOCKED))
}
