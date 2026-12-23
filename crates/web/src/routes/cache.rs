use std::sync::Arc;

use axum::{
    body::Bytes,
    http::{HeaderValue, header},
    response::{Html, IntoResponse, Response},
};
use maud::Html as MaudHtml;

use crate::{error::AppError, state::AppState, views::Viewer};

/// The old entry point (used by the project pages): a visitor or an admin.
pub async fn cached_page<F>(
    state: &AppState,
    admin: bool,
    name: &str,
    render: F,
) -> Result<Response, AppError>
where
    F: Future<Output = Result<MaudHtml, AppError>>,
{
    cached_page_for(state, Viewer::from_admin(admin), name, render).await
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
            render.await.map(|markup| Bytes::from(markup.into_string()))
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
/// logged-in user. Those variants are also marked private and must not be stored.
fn page_response(page: Bytes, private: bool) -> Response {
    let mut response = Html(page).into_response();
    let headers = response.headers_mut();

    headers.append(header::VARY, HeaderValue::from_static("cookie"));

    if private {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
    }

    response
}
