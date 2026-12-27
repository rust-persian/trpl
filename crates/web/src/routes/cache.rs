use std::sync::Arc;

use axum::{
    body::{Body, Bytes},
    extract::Request,
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{Html, IntoResponse, Response},
};
use maud::Html as MaudHtml;
use sha2::{Digest, Sha256};

use crate::{error::AppError, state::AppState, views::Viewer};

/// A rendered page and its fingerprint (`ETag`). The fingerprint is computed
/// once, when the page is rendered.
#[derive(Clone)]
pub struct CachedPage {
    pub body: Bytes,
    etag: HeaderValue,
}

impl CachedPage {
    pub fn new(body: Bytes) -> Self {
        let hash: String = Sha256::digest(&body)
            .iter()
            .take(8)
            .map(|byte| format!("{byte:02x}"))
            .collect();
        // Weak (`W/`), because the same page is also sent compressed.
        let etag =
            HeaderValue::from_str(&format!("W/\"{hash}\"")).expect("the ETag is plain ASCII");

        Self { body, etag }
    }
}

/// Returns the page from the cache, or renders it and stores it.
///
/// The cache holds one variant of every page per kind of viewer
/// (`public`, `contributor` and `admin`).
/// `try_get_with` also makes sure that when many visitors ask for the same
/// missing page at once, it is rendered only one time.
pub async fn cached_page_for<F>(
    state: &AppState,
    viewer: Viewer,
    name: &str,
    render: F,
) -> Result<Response, AppError>
where
    F: Future<Output = Result<MaudHtml, AppError>>,
{
    let key = format!("{}:{name}", viewer.cache_key());

    let page = state
        .pages
        .try_get_with(key, async {
            render
                .await
                .map(|markup| CachedPage::new(Bytes::from(markup.into_string())))
        })
        .await
        .map_err(unwrap_shared)?;

    Ok(page_response(page, viewer != Viewer::Guest))
}

/// The cache shares the error between waiting requests (`Arc`).
/// `AppError` cannot be cloned, so we rebuild an equal one.
fn unwrap_shared(error: Arc<AppError>) -> AppError {
    match &*error {
        AppError::NotFound => AppError::NotFound,
        other => AppError::Internal(anyhow::anyhow!("{other}")),
    }
}

/// `Vary: cookie` because the same address gives different HTML to a
/// logged-in user. Those variants must not be stored at all. A visitor's
/// browser may reuse a page for one minute, then it asks with the `ETag`.
fn page_response(page: CachedPage, private: bool) -> Response {
    let mut response = Html(page.body).into_response();
    let headers = response.headers_mut();

    headers.append(header::VARY, HeaderValue::from_static("cookie"));

    if private {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
    } else {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, max-age=60"),
        );
        headers.insert(header::ETAG, page.etag);
    }

    response
}

/// Answers `304 Not Modified` (no body) when the browser already has the
/// page with this `ETag`.
pub async fn conditional_get(request: Request, next: Next) -> Response {
    let wanted = request.headers().get(header::IF_NONE_MATCH).cloned();
    let is_read = matches!(*request.method(), Method::GET | Method::HEAD);
    let response = next.run(request).await;

    let Some(wanted) = wanted else {
        return response;
    };

    let unchanged = is_read
        && response.status() == StatusCode::OK
        && response
            .headers()
            .get(header::ETAG)
            .is_some_and(|etag| etag_matches(&wanted, etag));

    if !unchanged {
        return response;
    }

    let (mut parts, _) = response.into_parts();
    parts.status = StatusCode::NOT_MODIFIED;
    parts.headers.remove(header::CONTENT_TYPE);
    parts.headers.remove(header::CONTENT_LENGTH);

    Response::from_parts(parts, Body::empty())
}

/// `If-None-Match` can hold a list. `W/` is ignored in this comparison.
fn etag_matches(wanted: &HeaderValue, etag: &HeaderValue) -> bool {
    let (Ok(wanted), Ok(etag)) = (wanted.to_str(), etag.to_str()) else {
        return false;
    };
    let etag = etag.trim_start_matches("W/");

    wanted
        .split(',')
        .any(|item| item.trim().trim_start_matches("W/") == etag)
}
