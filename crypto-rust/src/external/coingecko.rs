use crate::config::CoinGeckoConfig;
use crate::models::{
    CoinGeckoDetail, CoinGeckoGlobalResponse, CoinGeckoListItem, CoinGeckoSearchResponse,
    CoinGeckoTrendingResponse, Exchange, GlobalData, OhlcPoint, PricePoint, SearchResult,
    SimplePrice, TrendingCoin,
};
use crate::utils::AppError;
use governor::{Quota, RateLimiter};
use reqwest::{Client, StatusCode};
use std::collections::HashMap;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, error, info, instrument, warn};

type GovernorRateLimiter = RateLimiter<
    governor::state::NotKeyed,
    governor::state::InMemoryState,
    governor::clock::DefaultClock,
>;

/// CoinGecko API client with rate limiting
pub struct CoinGeckoClient {
    client: Client,
    base_url: String,
    api_key: Option<String>,
    rate_limiter: Arc<GovernorRateLimiter>,
}

impl CoinGeckoClient {
    pub fn new(config: &CoinGeckoConfig) -> Result<Self, AppError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .gzip(true)
            .build()
            .map_err(|e| AppError::Config(format!("Failed to create HTTP client: {}", e)))?;

        let quota = Quota::per_minute(
            NonZeroU32::new(config.rate_limit_per_minute).unwrap_or(NonZeroU32::new(30).unwrap()),
        );
        let rate_limiter = Arc::new(RateLimiter::direct(quota));

        info!(
            "CoinGecko client initialized with rate limit: {} req/min",
            config.rate_limit_per_minute
        );

        Ok(Self {
            client,
            base_url: config.base_url.clone(),
            api_key: config.api_key.clone(),
            rate_limiter,
        })
    }

    async fn wait_for_rate_limit(&self) {
        self.rate_limiter.until_ready().await;
    }

    fn build_url(&self, endpoint: &str) -> String {
        format!("{}{}", self.base_url, endpoint)
    }

    fn add_api_key(&self, url: &str) -> String {
        if let Some(ref key) = self.api_key {
            if url.contains('?') {
                format!("{}&x_cg_demo_api_key={}", url, key)
            } else {
                format!("{}?x_cg_demo_api_key={}", url, key)
            }
        } else {
            url.to_string()
        }
    }

    #[instrument(skip(self), fields(endpoint))]
    async fn get<T: serde::de::DeserializeOwned>(&self, endpoint: &str) -> Result<T, AppError> {
        self.wait_for_rate_limit().await;

        let url = self.add_api_key(&self.build_url(endpoint));
        debug!("Fetching from CoinGecko: {}", endpoint);

        let response = self.client.get(&url).send().await?;
        let status = response.status();

        match status {
            StatusCode::OK => {
                let body = response.text().await?;
                serde_json::from_str(&body).map_err(|e| {
                    error!("Failed to parse CoinGecko response: {}", e);
                    AppError::ExternalApi(format!("Invalid response from CoinGecko: {}", e))
                })
            }
            StatusCode::TOO_MANY_REQUESTS => {
                warn!("CoinGecko rate limit exceeded");
                Err(AppError::RateLimited)
            }
            StatusCode::NOT_FOUND => Err(AppError::NotFound("Resource not found on CoinGecko".to_string())),
            _ => {
                let body = response.text().await.unwrap_or_default();
                error!("CoinGecko API error: {} - {}", status, body);
                Err(AppError::ExternalApi(format!(
                    "CoinGecko API error: {}",
                    status
                )))
            }
        }
    }

    /// Fetch list of coins with market data
    #[instrument(skip(self))]
    pub async fn get_coins_markets(
        &self,
        vs_currency: &str,
        page: u32,
        per_page: u32,
        order: &str,
        sparkline: bool,
        price_change_percentage: Option<&str>,
    ) -> Result<Vec<CoinGeckoListItem>, AppError> {
        let mut endpoint = format!(
            "/coins/markets?vs_currency={}&order={}&per_page={}&page={}&sparkline={}",
            vs_currency, order, per_page, page, sparkline
        );

        if let Some(pcp) = price_change_percentage {
            endpoint.push_str(&format!("&price_change_percentage={}", pcp));
        }

        self.get(&endpoint).await
    }

    /// Fetch detailed coin information
    #[instrument(skip(self))]
    pub async fn get_coin_detail(&self, id: &str) -> Result<CoinGeckoDetail, AppError> {
        let endpoint = format!(
            "/coins/{}?localization=false&tickers=false&market_data=true&community_data=false&developer_data=false&sparkline=false",
            id
        );
        self.get(&endpoint).await
    }

    /// Fetch historical market data
    #[instrument(skip(self))]
    pub async fn get_coin_market_chart(
        &self,
        id: &str,
        vs_currency: &str,
        days: u32,
        interval: Option<&str>,
    ) -> Result<Vec<PricePoint>, AppError> {
        let mut endpoint = format!(
            "/coins/{}/market_chart?vs_currency={}&days={}",
            id, vs_currency, days
        );

        if let Some(int) = interval {
            endpoint.push_str(&format!("&interval={}", int));
        }

        #[derive(serde::Deserialize)]
        struct ChartResponse {
            prices: Vec<Vec<f64>>,
            market_caps: Vec<Vec<f64>>,
            total_volumes: Vec<Vec<f64>>,
        }

        let resp: ChartResponse = self.get(&endpoint).await?;

        let points: Vec<PricePoint> = resp
            .prices
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let market_cap = resp.market_caps.get(i).and_then(|mc| mc.get(1).copied());
                let volume = resp.total_volumes.get(i).and_then(|v| v.get(1).copied());

                PricePoint {
                    timestamp: p.first().copied().unwrap_or_default() as i64,
                    price: p.get(1).copied().unwrap_or_default(),
                    market_cap,
                    volume,
                }
            })
            .collect();

        Ok(points)
    }

    /// Fetch OHLC candlestick data
    #[instrument(skip(self))]
    pub async fn get_coin_ohlc(
        &self,
        id: &str,
        vs_currency: &str,
        days: u32,
    ) -> Result<Vec<OhlcPoint>, AppError> {
        let endpoint = format!(
            "/coins/{}/ohlc?vs_currency={}&days={}",
            id, vs_currency, days
        );

        let data: Vec<Vec<f64>> = self.get(&endpoint).await?;

        let ohlc: Vec<OhlcPoint> = data
            .into_iter()
            .filter_map(|candle| {
                if candle.len() >= 5 {
                    Some(OhlcPoint {
                        timestamp: candle[0] as i64,
                        open: candle[1],
                        high: candle[2],
                        low: candle[3],
                        close: candle[4],
                    })
                } else {
                    None
                }
            })
            .collect();

        Ok(ohlc)
    }

    /// Fetch simple prices for multiple coins
    #[instrument(skip(self))]
    pub async fn get_simple_price(
        &self,
        ids: &str,
        vs_currencies: &str,
        include_market_cap: bool,
        include_24hr_vol: bool,
        include_24hr_change: bool,
        include_last_updated_at: bool,
    ) -> Result<HashMap<String, SimplePrice>, AppError> {
        let endpoint = format!(
            "/simple/price?ids={}&vs_currencies={}&include_market_cap={}&include_24hr_vol={}&include_24hr_change={}&include_last_updated_at={}",
            ids, vs_currencies, include_market_cap, include_24hr_vol, include_24hr_change, include_last_updated_at
        );

        #[derive(serde::Deserialize)]
        struct PriceResponse {
            #[serde(flatten)]
            prices: HashMap<String, serde_json::Value>,
        }

        let resp: PriceResponse = self.get(&endpoint).await?;

        let mut result = HashMap::new();
        for (coin_id, value) in resp.prices {
            if let Ok(obj) = serde_json::from_value::<HashMap<String, f64>>(value.clone()) {
                let simple_price = SimplePrice {
                    usd: obj.get("usd").copied(),
                    usd_market_cap: obj.get("usd_market_cap").copied(),
                    usd_24h_vol: obj.get("usd_24h_vol").copied(),
                    usd_24h_change: obj.get("usd_24h_change").copied(),
                    last_updated_at: obj.get("last_updated_at").map(|v| *v as i64),
                };
                result.insert(coin_id, simple_price);
            }
        }

        Ok(result)
    }

    /// Fetch global market statistics
    #[instrument(skip(self))]
    pub async fn get_global(&self) -> Result<GlobalData, AppError> {
        let resp: CoinGeckoGlobalResponse = self.get("/global").await?;
        Ok(resp.data.into())
    }

    /// Fetch trending coins
    #[instrument(skip(self))]
    pub async fn get_trending(&self) -> Result<Vec<TrendingCoin>, AppError> {
        let resp: CoinGeckoTrendingResponse = self.get("/search/trending").await?;
        Ok(resp.coins.into_iter().map(|c| c.item.into()).collect())
    }

    /// Search for coins, exchanges, categories
    #[instrument(skip(self))]
    pub async fn search(&self, query: &str) -> Result<SearchResult, AppError> {
        let endpoint = format!("/search?query={}", urlencoding::encode(query));
        let resp: CoinGeckoSearchResponse = self.get(&endpoint).await?;
        Ok(resp.into())
    }

    /// Fetch exchanges list
    #[instrument(skip(self))]
    pub async fn get_exchanges(&self, page: u32, per_page: u32) -> Result<Vec<Exchange>, AppError> {
        let endpoint = format!("/exchanges?per_page={}&page={}", per_page, page);
        self.get(&endpoint).await
    }

    /// Health check - ping CoinGecko API
    #[instrument(skip(self))]
    pub async fn ping(&self) -> Result<u64, AppError> {
        let start = std::time::Instant::now();
        let _: serde_json::Value = self.get("/ping").await?;
        Ok(start.elapsed().as_millis() as u64)
    }
}
