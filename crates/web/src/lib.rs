use anyhow::Context;
use sea_orm::{ConnectOptions, Database};
use std::time::Duration;
use tokio::signal::unix::{SignalKind, signal};

mod auth;
mod config;
mod error;
mod queries;
mod routes;
mod security;
mod seed;
mod state;
mod views;

use config::Config;
use state::AppState;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;

    if config.site_url.is_none() {
        tracing::warn!("PUBLIC_URL is not set: no canonical links and no sitemap");
    }
    views::init_site_url(config.site_url);

    let mut options = ConnectOptions::new(config.database_url.clone());
    options
        .max_connections(10)
        .min_connections(1)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .sqlx_logging(false);

    let db = Database::connect(options).await?;

    seed::seed_admin(&db).await?;

    // Compute the dummy password hash now, not during the first login.
    auth::warm_up().await;

    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .with_context(|| format!("failed to bind {}", config.bind_addr))?;
    tracing::info!("listening on http://{}", listener.local_addr()?);

    let state = AppState::new(
        db,
        config.cookie_secure,
        config.github,
        config.password_login,
    );

    // Without this, a deploy would cut the requests that are still running.
    axum::serve(listener, routes::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

/// Finishes when the process is asked to stop: Ctrl+C in a terminal, or
/// `SIGTERM` from Docker. The server then takes no new requests, answers the
/// ones it already has and exits.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::warn!("cannot listen for Ctrl+C: {e}");
            std::future::pending::<()>().await;
        }
    };

    let terminate = async {
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(e) => {
                tracing::warn!("cannot listen for SIGTERM: {e}");
                std::future::pending::<()>().await;
            }
        }
    };

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }

    tracing::info!("shutting down");
}
