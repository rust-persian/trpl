use crate::state::AppState;
use anyhow::Context;
use sea_orm::Database;

mod error;
mod queries;
mod routes;
mod state;
mod views;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = Database::connect(url).await?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    // axum::serve(listener, routes::router()).await?;
    axum::serve(listener, routes::router(AppState { db })).await?;

    Ok(())
}
