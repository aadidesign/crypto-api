use crate::cache::{CacheClient, CacheKeys, CacheTTL};
use crate::external::CoinGeckoClient;
use crate::models::{Exchange, GlobalData, OhlcPoint, PricePoint, SimplePrice};
use crate::repositories::MarketRepository;
use crate::utils::AppResult;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::instrument;

/// Service for market data business logic
pub struct MarketService {
    coingecko: Arc<CoinGeckoClient>,
    cache: Arc<CacheClient>,
    repo: MarketRepository,
}

impl MarketService {
    pub fn new(
        coingecko: Arc<CoinGeckoClient>,
        cache: Arc<CacheClient>,
        repo: MarketRepository,
    ) -> Self {
        Self {
            coingecko,
            cache,
            repo,
        }
    }

    /// Get simple prices for multiple coins
    #[instrument(skip(self))]
    pub async fn get_simple_prices(
        &self,
        ids: &str,
        include_market_cap: bool,
        include_24hr_vol: bool,
        include_24hr_change: bool,
    ) -> AppResult<HashMap<String, SimplePrice>> {
        let cache_key = CacheKeys::simple_prices(ids);

        self.cache
            .get_or_set(&cache_key, CacheTTL::SIMPLE_PRICES, || async {
                self.coingecko
                    .get_simple_price(
                        ids,
                        "usd",
                        include_market_cap,
                        include_24hr_vol,
                        include_24hr_change,
                        true,
                    )
                    .await
            })
            .await
    }

    /// Get price history for a coin
    #[instrument(skip(self))]
    pub async fn get_price_history(
        &self,
        coin_id: &str,
        days: u32,
        interval: Option<&str>,
    ) -> AppResult<Vec<PricePoint>> {
        let cache_key = CacheKeys::price_history(coin_id, days);

        self.cache
            .get_or_set(&cache_key, CacheTTL::PRICE_HISTORY, || async {
                self.coingecko
                    .get_coin_market_chart(coin_id, "usd", days, interval)
                    .await
            })
            .await
    }

    /// Get OHLC candlestick data
    #[instrument(skip(self))]
    pub async fn get_ohlc(&self, coin_id: &str, days: u32) -> AppResult<Vec<OhlcPoint>> {
        let cache_key = CacheKeys::ohlc(coin_id, days);

        self.cache
            .get_or_set(&cache_key, CacheTTL::OHLC, || async {
                self.coingecko.get_coin_ohlc(coin_id, "usd", days).await
            })
            .await
    }

    /// Get global market statistics
    #[instrument(skip(self))]
    pub async fn get_global(&self) -> AppResult<GlobalData> {
        let cache_key = CacheKeys::global();

        self.cache
            .get_or_set(&cache_key, CacheTTL::GLOBAL, || async {
                self.coingecko.get_global().await
            })
            .await
    }

    /// Get exchanges list
    #[instrument(skip(self))]
    pub async fn get_exchanges(&self, page: u32, per_page: u32) -> AppResult<Vec<Exchange>> {
        let cache_key = CacheKeys::exchanges(page, per_page);

        self.cache
            .get_or_set(&cache_key, CacheTTL::EXCHANGES, || async {
                self.coingecko.get_exchanges(page, per_page).await
            })
            .await
    }

    /// Database health check
    #[instrument(skip(self))]
    pub async fn check_database_health(&self) -> AppResult<u64> {
        self.repo.ping().await
    }
}
