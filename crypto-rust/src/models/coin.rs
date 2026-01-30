use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Core coin metadata stored in database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Coin {
    pub id: String,
    pub symbol: String,
    pub name: String,
    #[sqlx(default)]
    pub image_url: Option<String>,
    #[sqlx(default)]
    pub description: Option<String>,
    #[sqlx(default)]
    pub homepage_url: Option<String>,
    #[sqlx(default)]
    pub github_url: Option<String>,
    #[sqlx(default)]
    pub twitter_handle: Option<String>,
    #[sqlx(default)]
    pub reddit_url: Option<String>,
    #[sqlx(default)]
    pub genesis_date: Option<NaiveDate>,
    #[sqlx(default)]
    pub hashing_algorithm: Option<String>,
    #[sqlx(default)]
    pub categories: Option<sqlx::types::Json<Vec<String>>>,
    #[sqlx(default)]
    pub platforms: Option<sqlx::types::Json<std::collections::HashMap<String, String>>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Simplified coin for list responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoinSummary {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub image: Option<String>,
    pub current_price: Option<Decimal>,
    pub market_cap: Option<Decimal>,
    pub market_cap_rank: Option<i32>,
    pub price_change_percentage_24h: Option<Decimal>,
    pub total_volume: Option<Decimal>,
}

/// Detailed coin response with full metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoinDetail {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub image: CoinImage,
    pub description: Option<String>,
    pub links: CoinLinks,
    pub genesis_date: Option<String>,
    pub hashing_algorithm: Option<String>,
    pub categories: Vec<String>,
    pub platforms: std::collections::HashMap<String, String>,
    pub market_data: Option<MarketDataDetail>,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoinImage {
    pub thumb: Option<String>,
    pub small: Option<String>,
    pub large: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoinLinks {
    pub homepage: Vec<String>,
    pub blockchain_site: Vec<String>,
    pub official_forum_url: Vec<String>,
    pub chat_url: Vec<String>,
    pub announcement_url: Vec<String>,
    pub twitter_screen_name: Option<String>,
    pub facebook_username: Option<String>,
    pub telegram_channel_identifier: Option<String>,
    pub subreddit_url: Option<String>,
    pub repos_url: ReposUrl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReposUrl {
    pub github: Vec<String>,
    pub bitbucket: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataDetail {
    pub current_price: PriceData,
    pub market_cap: PriceData,
    pub market_cap_rank: Option<i32>,
    pub fully_diluted_valuation: PriceData,
    pub total_volume: PriceData,
    pub high_24h: PriceData,
    pub low_24h: PriceData,
    pub price_change_24h: Option<Decimal>,
    pub price_change_percentage_24h: Option<Decimal>,
    pub price_change_percentage_7d: Option<Decimal>,
    pub price_change_percentage_14d: Option<Decimal>,
    pub price_change_percentage_30d: Option<Decimal>,
    pub price_change_percentage_60d: Option<Decimal>,
    pub price_change_percentage_200d: Option<Decimal>,
    pub price_change_percentage_1y: Option<Decimal>,
    pub market_cap_change_24h: Option<Decimal>,
    pub market_cap_change_percentage_24h: Option<Decimal>,
    pub circulating_supply: Option<Decimal>,
    pub total_supply: Option<Decimal>,
    pub max_supply: Option<Decimal>,
    pub ath: PriceData,
    pub ath_change_percentage: PriceData,
    pub ath_date: DateData,
    pub atl: PriceData,
    pub atl_change_percentage: PriceData,
    pub atl_date: DateData,
    pub last_updated: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PriceData {
    pub usd: Option<Decimal>,
    pub eur: Option<Decimal>,
    pub gbp: Option<Decimal>,
    pub btc: Option<Decimal>,
    pub eth: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DateData {
    pub usd: Option<String>,
    pub eur: Option<String>,
    pub gbp: Option<String>,
    pub btc: Option<String>,
    pub eth: Option<String>,
}

/// CoinGecko API response for coin list
#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoListItem {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub image: Option<String>,
    pub current_price: Option<f64>,
    pub market_cap: Option<f64>,
    pub market_cap_rank: Option<i32>,
    pub fully_diluted_valuation: Option<f64>,
    pub total_volume: Option<f64>,
    pub high_24h: Option<f64>,
    pub low_24h: Option<f64>,
    pub price_change_24h: Option<f64>,
    pub price_change_percentage_24h: Option<f64>,
    pub market_cap_change_24h: Option<f64>,
    pub market_cap_change_percentage_24h: Option<f64>,
    pub circulating_supply: Option<f64>,
    pub total_supply: Option<f64>,
    pub max_supply: Option<f64>,
    pub ath: Option<f64>,
    pub ath_change_percentage: Option<f64>,
    pub ath_date: Option<String>,
    pub atl: Option<f64>,
    pub atl_change_percentage: Option<f64>,
    pub atl_date: Option<String>,
    pub last_updated: Option<String>,
    pub sparkline_in_7d: Option<SparklineData>,
    pub price_change_percentage_1h_in_currency: Option<f64>,
    pub price_change_percentage_24h_in_currency: Option<f64>,
    pub price_change_percentage_7d_in_currency: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparklineData {
    pub price: Vec<f64>,
}

/// CoinGecko detailed coin response
#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoDetail {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub asset_platform_id: Option<String>,
    pub platforms: Option<std::collections::HashMap<String, Option<String>>>,
    pub block_time_in_minutes: Option<i32>,
    pub hashing_algorithm: Option<String>,
    pub categories: Option<Vec<String>>,
    pub description: Option<std::collections::HashMap<String, String>>,
    pub links: Option<CoinGeckoLinks>,
    pub image: Option<CoinGeckoImage>,
    pub genesis_date: Option<String>,
    pub market_cap_rank: Option<i32>,
    pub market_data: Option<CoinGeckoMarketData>,
    pub last_updated: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoLinks {
    pub homepage: Option<Vec<String>>,
    pub blockchain_site: Option<Vec<String>>,
    pub official_forum_url: Option<Vec<String>>,
    pub chat_url: Option<Vec<String>>,
    pub announcement_url: Option<Vec<String>>,
    pub twitter_screen_name: Option<String>,
    pub facebook_username: Option<String>,
    pub telegram_channel_identifier: Option<String>,
    pub subreddit_url: Option<String>,
    pub repos_url: Option<CoinGeckoReposUrl>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoReposUrl {
    pub github: Option<Vec<String>>,
    pub bitbucket: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoImage {
    pub thumb: Option<String>,
    pub small: Option<String>,
    pub large: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoMarketData {
    pub current_price: Option<std::collections::HashMap<String, f64>>,
    pub market_cap: Option<std::collections::HashMap<String, f64>>,
    pub market_cap_rank: Option<i32>,
    pub fully_diluted_valuation: Option<std::collections::HashMap<String, f64>>,
    pub total_volume: Option<std::collections::HashMap<String, f64>>,
    pub high_24h: Option<std::collections::HashMap<String, f64>>,
    pub low_24h: Option<std::collections::HashMap<String, f64>>,
    pub price_change_24h: Option<f64>,
    pub price_change_percentage_24h: Option<f64>,
    pub price_change_percentage_7d: Option<f64>,
    pub price_change_percentage_14d: Option<f64>,
    pub price_change_percentage_30d: Option<f64>,
    pub price_change_percentage_60d: Option<f64>,
    pub price_change_percentage_200d: Option<f64>,
    pub price_change_percentage_1y: Option<f64>,
    pub market_cap_change_24h: Option<f64>,
    pub market_cap_change_percentage_24h: Option<f64>,
    pub circulating_supply: Option<f64>,
    pub total_supply: Option<f64>,
    pub max_supply: Option<f64>,
    pub ath: Option<std::collections::HashMap<String, f64>>,
    pub ath_change_percentage: Option<std::collections::HashMap<String, f64>>,
    pub ath_date: Option<std::collections::HashMap<String, String>>,
    pub atl: Option<std::collections::HashMap<String, f64>>,
    pub atl_change_percentage: Option<std::collections::HashMap<String, f64>>,
    pub atl_date: Option<std::collections::HashMap<String, String>>,
    pub last_updated: Option<String>,
}

impl From<CoinGeckoListItem> for CoinSummary {
    fn from(item: CoinGeckoListItem) -> Self {
        Self {
            id: item.id,
            symbol: item.symbol,
            name: item.name,
            image: item.image,
            current_price: item.current_price.map(|p| Decimal::from_f64_retain(p).unwrap_or_default()),
            market_cap: item.market_cap.map(|p| Decimal::from_f64_retain(p).unwrap_or_default()),
            market_cap_rank: item.market_cap_rank,
            price_change_percentage_24h: item.price_change_percentage_24h.map(|p| Decimal::from_f64_retain(p).unwrap_or_default()),
            total_volume: item.total_volume.map(|p| Decimal::from_f64_retain(p).unwrap_or_default()),
        }
    }
}
