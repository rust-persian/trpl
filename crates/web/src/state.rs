use axum::body::Bytes;
use moka::future::Cache;
use sea_orm::DatabaseConnection;
use std::{sync::Arc, time::Duration};

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    // keys: "index" or "chapter:<page>".
    pub pages: Cache<String, Bytes>,
    pub admin_password: Arc<str>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, admin_password: String) -> Self {
        let pages = Cache::builder()
            .max_capacity(400)
            .time_to_live(Duration::from_secs(120))
            .build();

        Self {
            db,
            pages,
            admin_password: admin_password.into(),
        }
    }
}
