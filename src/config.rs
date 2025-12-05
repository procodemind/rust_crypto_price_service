use crate::error::AppError;
use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub crypto_api_base_url: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, AppError> {
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

        // Default to Coingecko simple price API
        let crypto_api_base_url = env::var("CRYPTO_API_BASE_URL")
            .unwrap_or_else(|_| "https://api.coingecko.com/api/v3".to_string());

        Ok(Self {
            bind_addr,
            crypto_api_base_url,
        })
    }
}
