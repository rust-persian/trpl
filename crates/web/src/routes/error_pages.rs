//! Turns every plain error answer into a designed page.
//!
//! The handlers and layers keep answering with a status and a short text (or
//! nothing). This one middleware looks at each answer on its way out, so a new
//! handler gets the designed pages without doing anything.

use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::Response,
};

use super::reader::viewer_of;
use crate::{
    state::AppState,
    views::{self, Denial, Viewer},
};

pub async fn render(State(state): State<AppState>, request: Request, next: Next) -> Response {
    // Read what we need before `next.run` takes the request.
    let wants_html = accepts_html(request.headers());
    let can_retry = request.method() == Method::GET;
    let cookies = cookies_of(request.headers());

    let response = next.run(request).await;
    let status = response.status();
    let is_error = status.is_client_error() || status.is_server_error();

    // Leave alone: successful answers, requests of scripts and images, and
    // errors that already are a page (a form shown again with its message).
    if !is_error || !wants_html || is_html(response.headers()) {
        return response;
    }

    // Keep the status and the other headers (such as `Retry-After`),
    // replace only the body.
    let (mut parts, _) = response.into_parts();
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    parts
        .headers
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let denial = parts.extensions.get::<Denial>().copied();
    // A blocked user gets neither "login" nor a member menu in the top bar:
    // the page has its own logout button.
    let account = if denial == Some(Denial::Blocked) {
        None
    } else {
        account_of(&state, status, &cookies).await
    };
    let page = views::error_page(status, can_retry, account, denial).into_string();

    Response::from_parts(parts, Body::from(page))
}

/// Only the `Cookie` headers: enough to find the session.
fn cookies_of(headers: &HeaderMap) -> HeaderMap {
    headers
        .get_all(header::COOKIE)
        .iter()
        .map(|value| (header::COOKIE, value.clone()))
        .collect()
}

/// Who the top bar of the error page is for. `None` means "do not know".
async fn account_of(state: &AppState, status: StatusCode, cookies: &HeaderMap) -> Option<Viewer> {
    // Without a cookie nobody is logged in, and the database is not needed.
    if cookies.is_empty() {
        return Some(Viewer::Guest);
    }

    // A flood of requests (429) or a broken server (5xx) must not cause even
    // more work for the database.
    if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
        return None;
    }

    viewer_of(&state.db, cookies).await.ok()
}

/// A browser that opens a page says `Accept: text/html,…`. `fetch` in our
/// scripts and `<img>` do not.
fn accepts_html(headers: &HeaderMap) -> bool {
    header_contains(headers, header::ACCEPT, "text/html")
}

fn is_html(headers: &HeaderMap) -> bool {
    header_contains(headers, header::CONTENT_TYPE, "text/html")
}

fn header_contains(headers: &HeaderMap, name: header::HeaderName, part: &str) -> bool {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains(part))
}
