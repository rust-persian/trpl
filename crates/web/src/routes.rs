//! The router. Every group of pages has its own file:
//! - `reader`: the public pages (index and chapters),
//! - `search`: the search in the book and the projects,
//! - `projects`: the project cards, the project pages and their admin pages,
//! - `login`: login and logout,
//! - `admin`, `users`, `drafts`, `orphans`, `translate`: the admin pages,
//! - `cache`: the page cache and its response headers,
//! - `seo`: `robots.txt` and the sitemap,
//! - `avatars`: the cached GitHub profile photos,
//! - `rate_limit`: the limit on requests per address,
//! - `error_pages`: the designed pages for 404, 429, 500 and the others,
//! - `text`: small helpers for links, titles and Persian digits.

use std::{any::Any, time::Duration};

use axum::{
    Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderValue, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::{
        CompressionLayer,
        predicate::{DefaultPredicate, NotForContentType, Predicate},
    },
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{auth, error::AppError, security, state::AppState, views};

mod admin;
pub(crate) mod avatars;
pub(crate) mod cache;
mod drafts;
mod error_pages;
mod github;
mod login;
mod orphans;
mod outline;
mod project_review;
mod projects;
pub(crate) mod rate_limit;
mod reader;
mod review;
pub(crate) mod search;
mod seo;
mod suggest;
pub(crate) mod text;
mod translate;
mod users;

const CSP: &str = "default-src 'self'; img-src 'self' data:; \
                   style-src 'self' 'unsafe-inline'; \
                   connect-src 'self' https://play.rust-lang.org; \
                   object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'";

/// A request that takes longer than this is cancelled.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

pub fn router(state: AppState) -> Router {
    // Everything here needs a logged-in admin. A visitor is sent to the login
    // page; a logged-in contributor gets the 403 page.
    // The last `route_layer` is the outermost one: `no_store` covers even
    // what `require_admin` answers to everyone else.
    let admin = Router::new()
        .route("/admin", get(admin::dashboard))
        .route("/admin/drafts", get(drafts::list))
        .route("/admin/drafts/review", post(drafts::review))
        .route("/admin/suggestions", get(review::list))
        .route("/admin/suggestions/approve", post(review::approve))
        .route("/admin/suggestions/reject", post(review::reject))
        .route("/admin/project-suggestions", get(project_review::list))
        .route(
            "/admin/project-suggestions/approve",
            post(project_review::approve),
        )
        .route(
            "/admin/project-suggestions/reject",
            post(project_review::reject),
        )
        .route("/admin/orphans", get(orphans::list))
        .route("/admin/orphans/delete", post(orphans::delete))
        .route("/admin/orphans/delete-all", post(orphans::delete_all))
        .route(
            "/book/translate/new",
            get(translate::new_get).post(translate::new_post),
        )
        .route(
            "/book/translate/edit",
            get(translate::edit_get).post(translate::edit_post),
        )
        .route("/book/translate/delete", post(translate::delete))
        .route("/book/translate/status", post(translate::status))
        .layer(DefaultBodyLimit::max(256 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_admin,
        ))
        .route_layer(no_store());

    // The admin pages of the projects. A project text can be long (and a
    // Persian text grows about three times when a form encodes it), so this
    // group gets a bigger body limit (1 MiB). The text itself is limited
    // again inside the handler.
    let admin_projects = Router::new()
        .route("/admin/projects", get(projects::admin_list))
        .route(
            "/admin/projects/new",
            get(projects::new_get).post(projects::new_post),
        )
        .route(
            "/admin/projects/edit",
            get(projects::edit_get).post(projects::edit_post),
        )
        .route("/admin/projects/delete", post(projects::delete))
        .route("/admin/projects/visibility", post(projects::visibility))
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_admin,
        ))
        .route_layer(no_store());

    // Users and roles: the owner only. An admin who opens these pages gets
    // the 403 page. The forms are tiny, so the body limit is small.
    let owner = Router::new()
        .route("/admin/users", get(users::list))
        .route("/admin/users/role", post(users::change_role))
        .route("/admin/users/delete", post(users::delete))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_owner,
        ))
        .route_layer(no_store());

    // The pages of contributors: any logged-in user who is not blocked.
    // They only write suggestions; nothing here changes the book itself.
    let member = Router::new()
        .route(
            "/suggest/translation",
            get(suggest::form_get).post(suggest::form_post),
        )
        .route("/account/suggestions", get(suggest::mine))
        .route("/account/suggestions/pending", get(suggest::pending))
        .route("/account/suggestions/withdraw", post(suggest::withdraw))
        .route(
            "/account/project-suggestions/withdraw",
            post(suggest::withdraw_project),
        )
        .layer(DefaultBodyLimit::max(256 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_member,
        ))
        .route_layer(no_store());

    // Project suggestions. Like `member`, but a project text is long (a Persian
    // text grows about three times when a form encodes it), so 1 MiB.
    // The live preview is here too: it only renders text, and it is the same
    // for staff and contributors (staff are members as well).
    let member_projects = Router::new()
        .route(
            "/suggest/project",
            get(projects::suggest::form_get).post(projects::suggest::form_post),
        )
        .route("/admin/projects/preview", post(projects::preview))
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_member,
        ))
        .route_layer(no_store());

    // Login and logout are public. Small body limit: the password is hashed
    // with Argon2, so huge bodies must not reach it.
    let login = Router::new()
        .route(auth::LOGIN_PATH, get(login::page))
        .route(
            "/admin/emergency",
            get(login::emergency_page).post(login::submit),
        )
        .route(auth::LOGOUT_PATH, post(login::logout))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .route_layer(middleware::from_fn(security::check_origin))
        .route_layer(no_store());

    // Login with GitHub: two public GET pages. Their answers must never
    // stay in any cache.
    let github_auth = Router::new()
        .route("/auth/github", get(github::start))
        .route("/auth/github/callback", get(github::callback))
        .route_layer(no_store());

    let assets = Router::new()
        .nest_service("/book/img", ServeDir::new("upstream/book/src/img"))
        .nest_service("/static", ServeDir::new("static"))
        // Browsers ask for this address by themselves.
        .route_service("/favicon.ico", ServeFile::new("static/icons/favicon.ico"))
        .layer(middleware::from_fn(static_cache_control));

    let compression = CompressionLayer::new()
        .compress_when(DefaultPredicate::new().and(NotForContentType::new("font/")));

    let app = Router::new()
        .route("/", get(reader::index))
        .route("/book/{page}", get(reader::chapter))
        .route("/search", get(search::results))
        .route("/projects", get(projects::index))
        .route("/projects/{slug}", get(projects::show))
        .route("/health", get(health))
        .route("/assets/site.css", get(stylesheet))
        .route("/avatars/{id}", get(avatars::show))
        .route("/robots.txt", get(seo::robots))
        .route("/sitemap.xml", get(seo::sitemap))
        .merge(admin)
        .merge(admin_projects)
        .merge(owner)
        .merge(member)
        .merge(member_projects)
        .merge(login)
        .merge(github_auth)
        .merge(assets)
        // A panic becomes a normal 500 answer. It must be the innermost layer,
        // so the answer also gets the security headers.
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(middleware::from_fn(cache::conditional_get))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::limit,
        ))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            REQUEST_TIMEOUT,
        ))
        // Outside the layers above, so their errors (404, 429, 500, 503)
        // become designed pages too.
        .layer(middleware::from_fn_with_state(
            state.clone(),
            error_pages::render,
        ))
        .layer(security_header("content-security-policy", CSP))
        .layer(security_header("x-content-type-options", "nosniff"))
        .layer(security_header("x-frame-options", "DENY"))
        .layer(security_header("referrer-policy", "same-origin"))
        .layer(security_header("cross-origin-opener-policy", "same-origin"))
        .layer(security_header(
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=()",
        ));

    // HSTS only makes sense behind HTTPS (the same switch as the Secure cookie).
    let app = if state.cookie_secure {
        app.layer(security_header(
            "strict-transport-security",
            "max-age=31536000",
        ))
    } else {
        app
    };

    app.layer(compression)
        // The span adds the method and the path to every log line of a request.
        // Only the path: a query can hold one-time codes.
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request| {
                tracing::info_span!(
                    "request",
                    method = %request.method(),
                    path = %request.uri().path(),
                )
            }),
        )
        .with_state(state)
}

/// All CSS files in one answer (see `views/assets.rs`).
async fn stylesheet(uri: Uri) -> Response {
    let cache_control = if views::is_current_stylesheet(uri.query()) {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };

    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, cache_control),
        ],
        views::stylesheet_body(),
    )
        .into_response()
}

/// The panic itself is already printed by Rust's panic hook.
fn panic_response(_panic: Box<dyn Any + Send + 'static>) -> Response {
    (StatusCode::INTERNAL_SERVER_ERROR, "خطای داخلی سرور!").into_response()
}

fn security_header(name: &'static str, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(
        header::HeaderName::from_static(name),
        HeaderValue::from_static(value),
    )
}

/// Pages of the admin and the login form must never stay in any cache.
fn no_store() -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::overriding(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))
}

/// fonts: 1 year
///
/// images and `/favicon.ico`: 1 day
///
/// CSS, JS and icons: 1 year when the address has the current version (`?v=…`),
/// otherwise the browser asks every time (Last-Modified)
async fn static_cache_control(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let versioned = views::is_current_asset(&path, request.uri().query());
    let mut response = next.run(request).await;

    if response.status().is_success() {
        let value = if path.starts_with("/static/fonts/") || versioned {
            "public, max-age=31536000, immutable"
        } else if path.starts_with("/book/img/") || path == "/favicon.ico" {
            "public, max-age=86400"
        } else {
            "no-cache"
        };

        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(value));
    }

    response
}

async fn health(State(state): State<AppState>) -> Result<&'static str, AppError> {
    state.db.ping().await?;
    Ok("ok")
}
