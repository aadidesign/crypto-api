use serde::{Deserialize, Serialize};
use validator::Validate;

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ApiError>,
    pub meta: Option<ResponseMeta>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: None,
        }
    }

    pub fn success_with_meta(data: T, meta: ResponseMeta) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: Some(meta),
        }
    }

    pub fn error(error: ApiError) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            data: None,
            error: Some(error),
            meta: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    pub fn not_found(resource: &str) -> Self {
        Self::new("NOT_FOUND", format!("{} not found", resource))
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new("BAD_REQUEST", message)
    }

    pub fn internal_error() -> Self {
        Self::new("INTERNAL_ERROR", "An internal error occurred")
    }

    pub fn external_api_error(message: impl Into<String>) -> Self {
        Self::new("EXTERNAL_API_ERROR", message)
    }

    pub fn rate_limited() -> Self {
        Self::new("RATE_LIMITED", "Too many requests. Please try again later.")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ResponseMeta {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub total: Option<u64>,
    pub total_pages: Option<u32>,
}

impl ResponseMeta {
    pub fn paginated(page: u32, per_page: u32, total: u64) -> Self {
        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u32;
        Self {
            page: Some(page),
            per_page: Some(per_page),
            total: Some(total),
            total_pages: Some(total_pages),
        }
    }
}

/// Query parameters for coin list
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CoinListQuery {
    #[validate(range(min = 1, max = 250))]
    pub per_page: Option<u32>,
    #[validate(range(min = 1))]
    pub page: Option<u32>,
    pub order: Option<CoinOrder>,
    pub sparkline: Option<bool>,
    pub price_change_percentage: Option<String>,
    pub category: Option<String>,
}

impl Default for CoinListQuery {
    fn default() -> Self {
        Self {
            per_page: Some(100),
            page: Some(1),
            order: Some(CoinOrder::MarketCapDesc),
            sparkline: Some(false),
            price_change_percentage: None,
            category: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CoinOrder {
    MarketCapDesc,
    MarketCapAsc,
    VolumeDesc,
    VolumeAsc,
    IdAsc,
    IdDesc,
}

impl std::fmt::Display for CoinOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoinOrder::MarketCapDesc => write!(f, "market_cap_desc"),
            CoinOrder::MarketCapAsc => write!(f, "market_cap_asc"),
            CoinOrder::VolumeDesc => write!(f, "volume_desc"),
            CoinOrder::VolumeAsc => write!(f, "volume_asc"),
            CoinOrder::IdAsc => write!(f, "id_asc"),
            CoinOrder::IdDesc => write!(f, "id_desc"),
        }
    }
}

/// Query parameters for history
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct HistoryQuery {
    #[validate(range(min = 1, max = 365))]
    pub days: Option<u32>,
    pub interval: Option<String>,
}

impl Default for HistoryQuery {
    fn default() -> Self {
        Self {
            days: Some(7),
            interval: None,
        }
    }
}

/// Query parameters for OHLC
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct OhlcQuery {
    pub days: Option<u32>, // 1, 7, 14, 30, 90, 180, 365, max
}

impl Default for OhlcQuery {
    fn default() -> Self {
        Self { days: Some(7) }
    }
}

/// Query parameters for simple price
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct SimplePriceQuery {
    #[validate(length(min = 1))]
    pub ids: String,
    pub vs_currencies: Option<String>,
    pub include_market_cap: Option<bool>,
    pub include_24hr_vol: Option<bool>,
    pub include_24hr_change: Option<bool>,
    pub include_last_updated_at: Option<bool>,
}

/// Query parameters for search
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct SearchQuery {
    #[validate(length(min = 1, max = 100))]
    pub query: String,
}

/// Query parameters for exchanges
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ExchangeQuery {
    #[validate(range(min = 1, max = 250))]
    pub per_page: Option<u32>,
    #[validate(range(min = 1))]
    pub page: Option<u32>,
}

impl Default for ExchangeQuery {
    fn default() -> Self {
        Self {
            per_page: Some(100),
            page: Some(1),
        }
    }
}

/// Health check response
#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub dependencies: DependencyHealth,
}

#[derive(Debug, Clone, Serialize)]
pub struct DependencyHealth {
    pub database: ServiceHealth,
    pub redis: ServiceHealth,
    pub coingecko: ServiceHealth,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceHealth {
    pub status: String,
    pub latency_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl ServiceHealth {
    pub fn healthy(latency_ms: u64) -> Self {
        Self {
            status: "healthy".to_string(),
            latency_ms: Some(latency_ms),
            error: None,
        }
    }

    pub fn unhealthy(error: impl Into<String>) -> Self {
        Self {
            status: "unhealthy".to_string(),
            latency_ms: None,
            error: Some(error.into()),
        }
    }
}

/// WebSocket messages
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WsMessage {
    #[serde(rename = "subscribe")]
    Subscribe { coins: Vec<String> },
    #[serde(rename = "unsubscribe")]
    Unsubscribe { coins: Vec<String> },
    #[serde(rename = "price_update")]
    PriceUpdate(PriceUpdateData),
    #[serde(rename = "error")]
    Error { message: String },
    #[serde(rename = "subscribed")]
    Subscribed { coins: Vec<String> },
    #[serde(rename = "unsubscribed")]
    Unsubscribed { coins: Vec<String> },
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "pong")]
    Pong,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceUpdateData {
    pub coin_id: String,
    pub symbol: String,
    pub price_usd: f64,
    pub price_change_24h: Option<f64>,
    pub market_cap: Option<f64>,
    pub volume_24h: Option<f64>,
    pub timestamp: i64,
}

/// Metrics endpoint response
#[derive(Debug, Clone, Serialize)]
pub struct MetricsResponse {
    pub uptime_seconds: u64,
    pub total_requests: u64,
    pub active_websocket_connections: u64,
    pub cache_hit_rate: f64,
    pub avg_response_time_ms: f64,
}
