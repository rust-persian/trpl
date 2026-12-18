use axum::body::Bytes;
use moka::future::Cache;
use sea_orm::DatabaseConnection;
use std::time::Duration;

use crate::auth::LoginLimiter;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    // keys: "public:index", "admin:index", "public:chapter:<page>", "admin:chapter:<page>".
    // The admin variant contains edit controls, so it must never be served to visitors.
    pub pages: Cache<String, Bytes>,
    /// Adds the `Secure` flag to the session cookie (use it behind HTTPS).
    pub cookie_secure: bool,
    /// Counts failed logins, so passwords cannot be guessed endlessly.
    pub login_limiter: LoginLimiter,
}

impl AppState {
    pub fn new(db: DatabaseConnection, cookie_secure: bool) -> Self {
        let pages = Cache::builder()
            .max_capacity(400)
            .time_to_live(Duration::from_secs(120))
            .build();

        Self {
            db,
            pages,
            cookie_secure,
            login_limiter: LoginLimiter::new(),
        }
    }
}
