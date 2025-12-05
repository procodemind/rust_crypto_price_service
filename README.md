# rust-crypto-price-service

A small async Rust microservice that exposes simple HTTP endpoints to fetch crypto prices and demonstrate production-style patterns:

- Async HTTP server using `axum` and `tokio`
- Outbound HTTP calls using `reqwest`
- Structured logging with `tracing`
- Configuration via environment variables
- Clean error handling and JSON responses

## Endpoints

- `GET /health`  
  Returns basic service health.

- `GET /crypto/:symbol/price`  
  Fetches the current USD price for a given symbol using the public Coingecko API.  
  Example: `/crypto/bitcoin/price`.

## Running locally

```bash
# Optional: set a custom bind address or API base
export BIND_ADDR=0.0.0.0:8080
export CRYPTO_API_BASE_URL=https://api.coingecko.com/api/v3

cargo run
```

Then in another terminal:

```bash
curl http://localhost:8080/health
curl http://localhost:8080/crypto/bitcoin/price
```

## Notes

This project is intentionally small but follows patterns that scale to larger services:

- Separation of config, routes, HTTP client, and error handling
- Explicit, typed errors
- Async I/O throughout
- Ready for extension with more routes, caching, auth, etc.
