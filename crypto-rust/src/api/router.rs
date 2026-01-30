use crate::api::handlers::{health::AppState, *};
use crate::api::middleware::{
    create_cors_layer, create_rate_limiter, rate_limit, request_id, request_logging,
    security_headers, RateLimiterState,
};
use crate::config::Settings;
use crate::websocket::ws_handler;
use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use std::time::Duration;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    timeout::TimeoutLayer,
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
};
use tracing::Level;

/// Create the main application router
pub fn create_router(state: AppState, settings: &Settings) -> Router {
    // Create rate limiter
    let rate_limiter = create_rate_limiter(
        settings.rate_limit.requests_per_second,
        settings.rate_limit.burst_size,
    );

    // API v1 routes
    let api_v1 = Router::new()
        // Health endpoints
        .route("/health", get(health_check))
        .route("/ping", get(ping))
        // Coin endpoints
        .route("/coins", get(list_coins))
        .route("/coins/:id", get(get_coin))
        .route("/coins/:id/market", get(get_coin_market))
        .route("/coins/:id/history", get(get_price_history))
        .route("/coins/:id/ohlc", get(get_ohlc))
        // Price endpoints
        .route("/prices", get(get_simple_prices))
        // Market endpoints
        .route("/global", get(get_global))
        .route("/trending", get(get_trending))
        .route("/exchanges", get(get_exchanges))
        // Search endpoint
        .route("/search", get(search));

    // WebSocket routes
    let ws_routes = Router::new().route("/prices", get(ws_handler));

    // Combine all routes
    Router::new()
        .nest("/api/v1", api_v1)
        .nest("/ws", ws_routes)
        .with_state(state)
        // Apply middleware layers (order matters - first added = last executed)
        .layer(
            ServiceBuilder::new()
                // Request timeout
                .layer(TimeoutLayer::new(Duration::from_secs(
                    settings.server.request_timeout_secs,
                )))
                // Compression
                .layer(CompressionLayer::new())
                // Tracing
                .layer(
                    TraceLayer::new_for_http()
                        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                        .on_response(DefaultOnResponse::new().level(Level::INFO)),
                )
                // CORS
                .layer(create_cors_layer())
                // Custom middleware
                .layer(middleware::from_fn(security_headers))
                .layer(middleware::from_fn(request_logging))
                .layer(middleware::from_fn(request_id)),
        )
        // Rate limiting (applied per-request)
        .layer(middleware::from_fn_with_state(rate_limiter, rate_limit))
}

/// Create a minimal router for testing
#[cfg(test)]
pub fn create_test_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/ping", get(ping))
        .route("/coins", get(list_coins))
        .with_state(state)
}
