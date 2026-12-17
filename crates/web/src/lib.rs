use crate::state::AppState;
use anyhow::Context;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::time::Duration;

mod auth;
mod error;
mod queries;
mod routes;
mod security;
mod state;
mod views;

const MIN_PASSWORD_LEN: usize = 12;

/// When there are no users yet, creates the first admin from
/// `ADMIN_EMAIL` and `ADMIN_PASSWORD`. Afterwards these variables are ignored.
async fn seed_admin(db: &DatabaseConnection) -> anyhow::Result<()> {
    if queries::count_users(db).await? > 0 {
        return Ok(());
    }

    let email = std::env::var("ADMIN_EMAIL")
        .context("ADMIN_EMAIL is not set (needed to create the first admin)")?
        .trim()
        .to_lowercase();
    let password = std::env::var("ADMIN_PASSWORD")
        .context("ADMIN_PASSWORD is not set (needed to create the first admin)")?;

    if !email.contains('@') {
        anyhow::bail!("ADMIN_EMAIL is not a valid email");
    }

    if password.chars().count() < MIN_PASSWORD_LEN {
        anyhow::bail!("ADMIN_PASSWORD must be at least {MIN_PASSWORD_LEN} characters");
    }

    queries::create_user(db, email.clone(), auth::hash_password(&password)?, true).await?;
    tracing::info!("created the first admin: {email}");

    Ok(())
}

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let cookie_secure = std::env::var("COOKIE_SECURE").is_ok_and(|v| v == "true" || v == "1");

    let mut options = ConnectOptions::new(url);
    options
        .max_connections(10)
        .min_connections(1)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .sqlx_logging(false);

    let db = Database::connect(options).await?;

    seed_admin(&db).await?;

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);

    axum::serve(listener, routes::router(AppState::new(db, cookie_secure))).await?;

    Ok(())
}
