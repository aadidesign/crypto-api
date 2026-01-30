use crate::cache::CacheClient;
use crate::external::CoinGeckoClient;
use crate::models::api::{ApiResponse, DependencyHealth, HealthResponse, ServiceHealth};
use crate::services::MarketService;
use axum::{extract::State, Json};
use std::sync::Arc;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub coingecko: Arc<CoinGeckoClient>,
    pub cache: Arc<CacheClient>,
    pub market_service: Arc<MarketService>,
    pub coin_service: Arc<crate::services::CoinService>,
    pub sync_service: Arc<crate::services::SyncService>,
}

/// Health check endpoint
/// GET /api/v1/health
pub async fn health_check(State(state): State<AppState>) -> Json<ApiResponse<HealthResponse>> {
    // Check database health
    let db_health = match state.market_service.check_database_health().await {
        Ok(latency) => ServiceHealth::healthy(latency),
        Err(e) => ServiceHealth::unhealthy(e.to_string()),
    };

    // Check Redis health
    let redis_health = match state.cache.ping().await {
        Ok(latency) => ServiceHealth::healthy(latency),
        Err(e) => ServiceHealth::unhealthy(e.to_string()),
    };

    // Check CoinGecko health
    let coingecko_health = match state.coingecko.ping().await {
        Ok(latency) => ServiceHealth::healthy(latency),
        Err(e) => ServiceHealth::unhealthy(e.to_string()),
    };

    let all_healthy = db_health.status == "healthy"
        && redis_health.status == "healthy"
        && coingecko_health.status == "healthy";

    let response = HealthResponse {
        status: if all_healthy {
            "healthy".to_string()
        } else {
            "degraded".to_string()
        },
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: chrono::Utc::now(),
        dependencies: DependencyHealth {
            database: db_health,
            redis: redis_health,
            coingecko: coingecko_health,
        },
    };

    Json(ApiResponse::success(response))
}

/// Simple ping endpoint
/// GET /api/v1/ping
pub async fn ping() -> &'static str {
    "pong"
}
