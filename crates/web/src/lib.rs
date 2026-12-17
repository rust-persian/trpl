use crate::state::AppState;
use anyhow::Context;
use sea_orm::{ConnectOptions, Database};
use std::time::Duration;

mod error;
mod queries;
mod routes;
mod security;
mod state;
mod views;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let admin_password = std::env::var("ADMIN_PASSWORD").context("ADMIN_PASSWORD is not set")?;

    if admin_password.len() < 12 {
        return Err("ADMIN_PASSWORD must be at least 12 characters".into());
    }

    let mut options = ConnectOptions::new(url);
    options
        .max_connections(10)
        .min_connections(1)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .sqlx_logging(false);

    let db = Database::connect(options).await?;

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);

    axum::serve(listener, routes::router(AppState::new(db, admin_password))).await?;

    Ok(())
}
