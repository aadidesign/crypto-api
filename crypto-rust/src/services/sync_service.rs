use crate::external::CoinGeckoClient;
use crate::models::PriceUpdateData;
use crate::utils::AppError;
use dashmap::DashMap;
use parking_lot::RwLock;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::time::interval;
use tracing::{debug, error, info, warn};

/// Service for background data synchronization and broadcasting
pub struct SyncService {
    coingecko: Arc<CoinGeckoClient>,
    price_sender: broadcast::Sender<PriceUpdateData>,
    subscribed_coins: Arc<RwLock<HashSet<String>>>,
    latest_prices: Arc<DashMap<String, PriceUpdateData>>,
}

impl SyncService {
    pub fn new(coingecko: Arc<CoinGeckoClient>) -> Self {
        let (price_sender, _) = broadcast::channel(1024);

        Self {
            coingecko,
            price_sender,
            subscribed_coins: Arc::new(RwLock::new(HashSet::new())),
            latest_prices: Arc::new(DashMap::new()),
        }
    }

    /// Subscribe to price updates for a coin
    pub fn subscribe(&self, coin_id: &str) {
        let mut coins = self.subscribed_coins.write();
        coins.insert(coin_id.to_string());
        info!("Subscribed to price updates for: {}", coin_id);
    }

    /// Unsubscribe from price updates for a coin
    pub fn unsubscribe(&self, coin_id: &str) {
        let mut coins = self.subscribed_coins.write();
        coins.remove(coin_id);
        info!("Unsubscribed from price updates for: {}", coin_id);
    }

    /// Get a receiver for price updates
    pub fn subscribe_to_updates(&self) -> broadcast::Receiver<PriceUpdateData> {
        self.price_sender.subscribe()
    }

    /// Get the list of subscribed coins
    pub fn get_subscribed_coins(&self) -> Vec<String> {
        self.subscribed_coins.read().iter().cloned().collect()
    }

    /// Get latest price for a coin
    pub fn get_latest_price(&self, coin_id: &str) -> Option<PriceUpdateData> {
        self.latest_prices.get(coin_id).map(|r| r.clone())
    }

    /// Start the background price sync task
    pub async fn start_price_sync(self: Arc<Self>, update_interval_secs: u64) {
        let mut ticker = interval(Duration::from_secs(update_interval_secs));

        info!(
            "Starting price sync service with {} second interval",
            update_interval_secs
        );

        loop {
            ticker.tick().await;

            let coins = self.get_subscribed_coins();

            if coins.is_empty() {
                debug!("No subscribed coins, skipping price sync");
                continue;
            }

            // Batch coins into groups of 250 (CoinGecko limit)
            for chunk in coins.chunks(250) {
                if let Err(e) = self.fetch_and_broadcast_prices(chunk).await {
                    error!("Failed to sync prices: {}", e);
                }
            }
        }
    }

    async fn fetch_and_broadcast_prices(&self, coin_ids: &[String]) -> Result<(), AppError> {
        let ids = coin_ids.join(",");

        debug!("Fetching prices for {} coins", coin_ids.len());

        let prices = self
            .coingecko
            .get_simple_price(&ids, "usd", true, true, true, true)
            .await?;

        let timestamp = chrono::Utc::now().timestamp();

        for (coin_id, price) in prices {
            let update = PriceUpdateData {
                coin_id: coin_id.clone(),
                symbol: coin_id.clone(), // We don't have symbol here, would need another call
                price_usd: price.usd.unwrap_or_default(),
                price_change_24h: price.usd_24h_change,
                market_cap: price.usd_market_cap,
                volume_24h: price.usd_24h_vol,
                timestamp,
            };

            // Store latest price
            self.latest_prices.insert(coin_id.clone(), update.clone());

            // Broadcast to subscribers
            if self.price_sender.send(update).is_err() {
                debug!("No active WebSocket subscribers");
            }
        }

        Ok(())
    }

    /// Add default popular coins to subscription
    pub fn add_default_subscriptions(&self) {
        let default_coins = vec![
            "bitcoin",
            "ethereum",
            "binancecoin",
            "solana",
            "ripple",
            "cardano",
            "dogecoin",
            "polkadot",
            "avalanche-2",
            "chainlink",
        ];

        let mut coins = self.subscribed_coins.write();
        for coin in default_coins {
            coins.insert(coin.to_string());
        }

        info!("Added {} default coin subscriptions", coins.len());
    }

    /// Get total number of subscribed coins
    pub fn subscription_count(&self) -> usize {
        self.subscribed_coins.read().len()
    }

    /// Get number of active broadcast receivers
    pub fn receiver_count(&self) -> usize {
        self.price_sender.receiver_count()
    }
}
