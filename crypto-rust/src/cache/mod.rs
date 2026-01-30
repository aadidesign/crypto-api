use crate::config::RedisConfig;
use crate::utils::AppError;
use redis::{aio::ConnectionManager, AsyncCommands, Client};
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, error, instrument};

/// Redis cache client with connection pooling
#[derive(Clone)]
pub struct CacheClient {
    conn: ConnectionManager,
    default_ttl: Duration,
}

impl CacheClient {
    pub async fn new(config: &RedisConfig) -> Result<Self, AppError> {
        let client = Client::open(config.url.as_str())
            .map_err(|e| AppError::Config(format!("Invalid Redis URL: {}", e)))?;

        let conn = ConnectionManager::new(client)
            .await
            .map_err(|e| AppError::Redis(e))?;

        Ok(Self {
            conn,
            default_ttl: Duration::from_secs(config.default_ttl_secs),
        })
    }

    /// Get a value from cache
    #[instrument(skip(self))]
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, AppError> {
        let mut conn = self.conn.clone();
        let data: Option<String> = conn.get(key).await?;

        match data {
            Some(json) => {
                debug!("Cache hit for key: {}", key);
                let value = serde_json::from_str(&json)?;
                Ok(Some(value))
            }
            None => {
                debug!("Cache miss for key: {}", key);
                Ok(None)
            }
        }
    }

    /// Set a value in cache with default TTL
    #[instrument(skip(self, value))]
    pub async fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<(), AppError> {
        self.set_with_ttl(key, value, self.default_ttl).await
    }

    /// Set a value in cache with custom TTL
    #[instrument(skip(self, value))]
    pub async fn set_with_ttl<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        let json = serde_json::to_string(value)?;
        conn.set_ex(key, json, ttl.as_secs()).await?;
        debug!("Cached key: {} with TTL: {:?}", key, ttl);
        Ok(())
    }

    /// Delete a key from cache
    #[instrument(skip(self))]
    pub async fn delete(&self, key: &str) -> Result<(), AppError> {
        let mut conn = self.conn.clone();
        conn.del(key).await?;
        debug!("Deleted cache key: {}", key);
        Ok(())
    }

    /// Delete keys matching a pattern
    #[instrument(skip(self))]
    pub async fn delete_pattern(&self, pattern: &str) -> Result<u64, AppError> {
        let mut conn = self.conn.clone();
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(pattern)
            .query_async(&mut conn)
            .await?;

        if keys.is_empty() {
            return Ok(0);
        }

        let count: u64 = conn.del(&keys).await?;
        debug!("Deleted {} keys matching pattern: {}", count, pattern);
        Ok(count)
    }

    /// Check if a key exists
    #[instrument(skip(self))]
    pub async fn exists(&self, key: &str) -> Result<bool, AppError> {
        let mut conn = self.conn.clone();
        let exists: bool = conn.exists(key).await?;
        Ok(exists)
    }

    /// Get or set with a closure (cache-aside pattern)
    pub async fn get_or_set<T, F, Fut>(
        &self,
        key: &str,
        ttl: Duration,
        fetch_fn: F,
    ) -> Result<T, AppError>
    where
        T: Serialize + DeserializeOwned,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T, AppError>>,
    {
        // Try to get from cache first
        if let Some(cached) = self.get::<T>(key).await? {
            return Ok(cached);
        }

        // Fetch fresh data
        let value = fetch_fn().await?;

        // Store in cache
        if let Err(e) = self.set_with_ttl(key, &value, ttl).await {
            error!("Failed to cache value for key {}: {}", key, e);
            // Don't fail the request, just log the error
        }

        Ok(value)
    }

    /// Health check - ping Redis
    #[instrument(skip(self))]
    pub async fn ping(&self) -> Result<u64, AppError> {
        let start = std::time::Instant::now();
        let mut conn = self.conn.clone();
        let _: String = redis::cmd("PING").query_async(&mut conn).await?;
        Ok(start.elapsed().as_millis() as u64)
    }

    /// Get connection for custom operations
    pub fn get_connection(&self) -> ConnectionManager {
        self.conn.clone()
    }
}

/// Cache key builders
pub struct CacheKeys;

impl CacheKeys {
    pub fn coin_detail(id: &str) -> String {
        format!("coin:{}", id)
    }

    pub fn coin_market(id: &str) -> String {
        format!("market:{}", id)
    }

    pub fn coins_list(page: u32, per_page: u32, order: &str) -> String {
        format!("coins:list:{}:{}:{}", page, per_page, order)
    }

    pub fn price_history(id: &str, days: u32) -> String {
        format!("history:{}:{}", id, days)
    }

    pub fn ohlc(id: &str, days: u32) -> String {
        format!("ohlc:{}:{}", id, days)
    }

    pub fn simple_prices(ids: &str) -> String {
        format!("prices:{}", ids)
    }

    pub fn trending() -> String {
        "trending".to_string()
    }

    pub fn global() -> String {
        "global".to_string()
    }

    pub fn search(query: &str) -> String {
        format!("search:{}", query.to_lowercase())
    }

    pub fn exchanges(page: u32, per_page: u32) -> String {
        format!("exchanges:{}:{}", page, per_page)
    }
}

/// Cache TTL constants
pub struct CacheTTL;

impl CacheTTL {
    pub const COIN_DETAIL: Duration = Duration::from_secs(300);     // 5 minutes
    pub const MARKET_DATA: Duration = Duration::from_secs(30);      // 30 seconds
    pub const COINS_LIST: Duration = Duration::from_secs(60);       // 1 minute
    pub const PRICE_HISTORY: Duration = Duration::from_secs(300);   // 5 minutes
    pub const OHLC: Duration = Duration::from_secs(300);            // 5 minutes
    pub const SIMPLE_PRICES: Duration = Duration::from_secs(30);    // 30 seconds
    pub const TRENDING: Duration = Duration::from_secs(300);        // 5 minutes
    pub const GLOBAL: Duration = Duration::from_secs(60);           // 1 minute
    pub const SEARCH: Duration = Duration::from_secs(300);          // 5 minutes
    pub const EXCHANGES: Duration = Duration::from_secs(300);       // 5 minutes
}
