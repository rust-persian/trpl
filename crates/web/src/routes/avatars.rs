//! `/avatars/{id}`: the GitHub profile photos, served by this server.
//!
//! - The browser of a visitor never talks to GitHub.
//! - A photo is asked from GitHub once a day and kept in memory.
//! - When GitHub cannot be reached, a plain SVG person is shown instead.

use std::time::{Duration, Instant};

use axum::{
    body::Bytes,
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response},
};
use moka::{Expiry, future::Cache};

use crate::{error::AppError, queries, state::AppState};

/// How long a real photo is kept, here and in the browser (one day).
const PHOTO_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// The fallback is kept only shortly, so the real photo comes back soon.
const FALLBACK_TTL: Duration = Duration::from_secs(5 * 60);

/// A visitor must not wait long for a slow GitHub.
const FETCH_TIMEOUT: Duration = Duration::from_secs(4);

/// A 48 pixel photo is a few kilobytes. Anything much bigger is refused.
const MAX_PHOTO_BYTES: usize = 256 * 1024;

const FALLBACK_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><circle cx="24" cy="24" r="24" fill="#8a8f98"/><circle cx="24" cy="19" r="8.5" fill="#fff"/><path d="M8.5 40c2-8 8.2-11.5 15.5-11.5S37.5 32 39.5 40a22 22 0 0 1-31 0z" fill="#fff"/></svg>"##;

#[derive(Clone)]
pub struct Avatar {
    content_type: &'static str,
    bytes: Bytes,
    is_fallback: bool,
}

impl Avatar {
    fn fallback() -> Self {
        Self {
            content_type: "image/svg+xml",
            bytes: Bytes::from_static(FALLBACK_SVG.as_bytes()),
            is_fallback: true,
        }
    }

    fn ttl(&self) -> Duration {
        if self.is_fallback {
            FALLBACK_TTL
        } else {
            PHOTO_TTL
        }
    }
}

/// Photos and fallbacks stay in the cache for different times.
struct AvatarExpiry;

impl Expiry<i64, Avatar> for AvatarExpiry {
    fn expire_after_create(&self, _id: &i64, avatar: &Avatar, _now: Instant) -> Option<Duration> {
        Some(avatar.ttl())
    }
}

/// `GitHub id -> photo`. Lives as long as the server process.
pub type AvatarCache = Cache<i64, Avatar>;

pub fn new_cache() -> AvatarCache {
    Cache::builder()
        .max_capacity(500)
        .expire_after(AvatarExpiry)
        .build()
}

pub async fn show(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    if let Some(avatar) = state.avatars.get(&id).await {
        return Ok(avatar_response(avatar));
    }

    // Only for our own users. Otherwise anybody could make this server ask
    // GitHub for millions of made-up ids.
    if !queries::is_github_user(&state.db, id).await? {
        return Err(AppError::NotFound);
    }

    // Many visitors at the same moment cause only one request to GitHub.
    let avatar = state
        .avatars
        .get_with(id, async {
            match fetch_photo(&state.http, id).await {
                Ok(avatar) => avatar,
                Err(e) => {
                    tracing::warn!("cannot fetch the avatar of GitHub user {id}: {e:#}");
                    Avatar::fallback()
                }
            }
        })
        .await;

    Ok(avatar_response(avatar))
}

async fn fetch_photo(http: &reqwest::Client, id: i64) -> anyhow::Result<Avatar> {
    // The host is fixed and `id` is a number, so the address is safe.
    let url = format!("https://avatars.githubusercontent.com/u/{id}?s=48&v=4");

    let mut response = http
        .get(url)
        .timeout(FETCH_TIMEOUT)
        .send()
        .await?
        .error_for_status()?;

    // Only normal picture types are passed on to the browser.
    let content_type = match response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
    {
        Some("image/png") => "image/png",
        Some("image/jpeg") => "image/jpeg",
        Some("image/gif") => "image/gif",
        Some("image/webp") => "image/webp",
        other => anyhow::bail!("unexpected content type: {other:?}"),
    };

    // Read piece by piece, so a huge answer never fills the memory.
    let mut bytes = Vec::new();

    while let Some(chunk) = response.chunk().await? {
        anyhow::ensure!(
            bytes.len() + chunk.len() <= MAX_PHOTO_BYTES,
            "the photo is too big"
        );
        bytes.extend_from_slice(&chunk);
    }

    Ok(Avatar {
        content_type,
        bytes: Bytes::from(bytes),
        is_fallback: false,
    })
}

/// The browser keeps the picture as long as the server does.
fn avatar_response(avatar: Avatar) -> Response {
    let cache_control = format!("public, max-age={}", avatar.ttl().as_secs());

    (
        [
            (header::CONTENT_TYPE, avatar.content_type.to_string()),
            (header::CACHE_CONTROL, cache_control),
        ],
        avatar.bytes,
    )
        .into_response()
}
