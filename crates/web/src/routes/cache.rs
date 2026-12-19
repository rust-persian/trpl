use std::sync::Arc;

use axum::{
    body::Bytes,
    http::{HeaderValue, header},
    response::{Html, IntoResponse, Response},
};
use maud::Html as MaudHtml;

use crate::{error::AppError, state::AppState};

/// Returns the page from the cache, or renders it and stores it.
///
/// The cache holds two variants of every page (`admin` and `public`).
/// `try_get_with` also makes sure that when many visitors ask for the same
/// missing page at once, it is rendered only one time.
pub async fn cached_page<F>(
    state: &AppState,
    admin: bool,
    name: &str,
    render: F,
) -> Result<Response, AppError>
where
    F: Future<Output = Result<MaudHtml, AppError>>,
{
    let key = format!("{}:{name}", if admin { "admin" } else { "public" });

    let page = state
        .pages
        .try_get_with(key, async {
            render.await.map(|markup| Bytes::from(markup.into_string()))
        })
        .await
        .map_err(unwrap_shared)?;

    Ok(page_response(page, admin))
}

/// The cache shares the error between waiting requests (`Arc`).
/// `AppError` cannot be cloned, so we rebuild an equal one.
fn unwrap_shared(error: Arc<AppError>) -> AppError {
    match &*error {
        AppError::NotFound => AppError::NotFound,
        other => AppError::Internal(anyhow::anyhow!("{other}")),
    }
}

/// `Vary: cookie` because the same address gives different HTML to an admin.
/// The admin variant is also marked private and must not be stored.
fn page_response(page: Bytes, admin: bool) -> Response {
    let mut response = Html(page).into_response();
    let headers = response.headers_mut();

    headers.append(header::VARY, HeaderValue::from_static("cookie"));

    if admin {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
    }

    response
}
