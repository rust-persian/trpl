use moka::future::Cache;
use sea_orm::DatabaseConnection;
use std::time::Duration;

use crate::{
    auth::LoginLimiter,
    config::GithubConfig,
    routes::{
        avatars::{self, AvatarCache},
        cache::CachedPage,
        rate_limit::RateLimiter,
        search::{self, IndexCache},
    },
};

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    // keys: "public:index", "admin:index", "public:chapter:<page>", "admin:chapter:<page>".
    // The admin variant contains edit controls, so it must never be served to visitors.
    pub pages: Cache<String, CachedPage>,
    /// The prepared texts of the search (see `routes/search.rs`).
    pub search_index: IndexCache,
    /// GitHub profile photos (see `routes/avatars.rs`).
    pub avatars: AvatarCache,
    /// Adds the `Secure` flag to the session cookie (use it behind HTTPS).
    pub cookie_secure: bool,
    /// Counts failed logins, so passwords cannot be guessed endlessly.
    pub login_limiter: LoginLimiter,
    /// Requests per address, per minute (see `routes/rate_limit.rs`).
    pub rate_limiter: RateLimiter,
    /// `None` when GitHub login is not configured.
    pub github: Option<GithubConfig>,
    /// One shared HTTP client (with a connection pool) for the calls to GitHub.
    pub http: reqwest::Client,
    /// The emergency login of the owner. When false, its page and its
    /// form do not exist (404).
    pub password_login: bool,
}

impl AppState {
    pub fn new(
        db: DatabaseConnection,
        cookie_secure: bool,
        github: Option<GithubConfig>,
        password_login: bool,
    ) -> Self {
        let pages = Cache::builder()
            // The limit is in bytes (64 MiB), so memory use stays bounded
            // whatever the size of the pages.
            .weigher(|key: &String, page: &CachedPage| {
                u32::try_from(key.len() + page.body.len()).unwrap_or(u32::MAX)
            })
            .max_capacity(64 * 1024 * 1024)
            .time_to_live(Duration::from_secs(120))
            .build();

        // GitHub requires a User-Agent header on every API call.
        let http = reqwest::Client::builder()
            .user_agent("trpl-persian")
            .timeout(Duration::from_secs(10))
            .build()
            .expect("the HTTP client settings are valid");

        Self {
            db,
            pages,
            search_index: search::new_cache(),
            avatars: avatars::new_cache(),
            cookie_secure,
            login_limiter: LoginLimiter::new(),
            rate_limiter: RateLimiter::new(),
            github,
            http,
            password_login,
        }
    }

    /// Call after every change of the book or a project: the cached pages and
    /// the search index are built again when they are next needed.
    pub fn content_changed(&self) {
        self.pages.invalidate_all();
        self.search_index.invalidate_all();
    }
}
