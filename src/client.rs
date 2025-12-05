use crate::error::AppError;
use reqwest::Client;
use serde::Deserialize;
use tracing::instrument;

#[derive(Clone)]
pub struct HttpClient {
    base_url: String,
    client: Client,
}

impl HttpClient {
    pub fn new(base_url: String) -> Self {
        Self {
            base_url,
            client: Client::new(),
        }
    }

    #[instrument(skip(self))]
    pub async fn fetch_price(&self, symbol: &str) -> Result<CryptoPriceResponse, AppError> {
        // For demo purposes, this calls Coingecko's simple price endpoint
        let url = format!(
            "{}/simple/price?ids={symbol}&vs_currencies=usd",
            self.base_url
        );

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(AppError::Upstream(format!(
                "upstream status: {}",
                resp.status()
            )));
        }

        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| AppError::Upstream(e.to_string()))?;

        // Response looks like: { "bitcoin": { "usd": 12345.67 } }
        let usd_price = json
            .get(symbol)
            .and_then(|v| v.get("usd"))
            .and_then(|v| v.as_f64())
            .ok_or_else(|| AppError::Upstream("unexpected upstream response shape".into()))?;

        Ok(CryptoPriceResponse {
            symbol: symbol.to_string(),
            usd_price,
        })
    }
}

#[derive(Debug, Deserialize, serde::Serialize)]
pub struct CryptoPriceResponse {
    pub symbol: String,
    pub usd_price: f64,
}
