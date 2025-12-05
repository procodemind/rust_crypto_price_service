mod config;
mod routes;
mod client;
mod error;

use crate::config::AppConfig;
use crate::routes::app_router;
use axum::Server;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), error::AppError> {
    // Initialize structured logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_crypto_price_service=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env()?;
    let addr: SocketAddr = config.bind_addr.parse().map_err(|e| {
        tracing::error!(error = ?e, "failed to parse bind address");
        error::AppError::Config("Invalid BIND_ADDR".into())
    })?;

    let http_client = client::HttpClient::new(config.crypto_api_base_url.clone());

    let app = app_router(http_client);

    tracing::info!(%addr, "starting HTTP server");

    Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .map_err(|e| {
            tracing::error!(error = ?e, "server error");
            error::AppError::Server(e.to_string())
        })?;

    Ok(())
}
