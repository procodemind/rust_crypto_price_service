use crate::client::{CryptoPriceResponse, HttpClient};
use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use std::sync::Arc;
use tracing::instrument;

#[derive(Clone)]
pub struct AppState {
    pub http_client: Arc<HttpClient>,
}

pub fn app_router(http_client: HttpClient) -> Router {
    let state = AppState {
        http_client: Arc::new(http_client),
    };

    Router::new()
        .route("/health", get(health))
        .route("/crypto/:symbol/price", get(get_crypto_price))
        .with_state(state)
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

#[instrument]
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
    })
}

#[instrument(skip(state))]
async fn get_crypto_price(
    Path(symbol): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<CryptoPriceResponse>, crate::error::AppError> {
    let normalized = symbol.to_lowercase();
    let price = state.http_client.fetch_price(&normalized).await?;
    Ok(Json(price))
}
