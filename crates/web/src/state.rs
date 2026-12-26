use axum::body::Bytes;
use moka::future::Cache;
use sea_orm::DatabaseConnection;
use std::time::Duration;

use crate::{
    auth::LoginLimiter,
    config::GithubConfig,
    routes::avatars::{self, AvatarCache},
};

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    // keys: "public:index", "admin:index", "public:chapter:<page>", "admin:chapter:<page>".
    // The admin variant contains edit controls, so it must never be served to visitors.
    pub pages: Cache<String, Bytes>,
    /// GitHub profile photos (see `routes/avatars.rs`).
    pub avatars: AvatarCache,
    /// Adds the `Secure` flag to the session cookie (use it behind HTTPS).
    pub cookie_secure: bool,
    /// Counts failed logins, so passwords cannot be guessed endlessly.
    pub login_limiter: LoginLimiter,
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
            .max_capacity(400)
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
            avatars: avatars::new_cache(),
            cookie_secure,
            login_limiter: LoginLimiter::new(),
            github,
            http,
            password_login,
        }
    }
}
