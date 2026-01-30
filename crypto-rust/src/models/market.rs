use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Market data snapshot stored in database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MarketData {
    pub id: i64,
    pub coin_id: String,
    pub price_usd: Option<Decimal>,
    pub price_btc: Option<Decimal>,
    pub market_cap_usd: Option<Decimal>,
    pub market_cap_rank: Option<i32>,
    pub fully_diluted_valuation: Option<Decimal>,
    pub total_volume_24h: Option<Decimal>,
    pub high_24h: Option<Decimal>,
    pub low_24h: Option<Decimal>,
    pub price_change_24h: Option<Decimal>,
    pub price_change_percentage_24h: Option<Decimal>,
    pub price_change_percentage_7d: Option<Decimal>,
    pub price_change_percentage_30d: Option<Decimal>,
    pub market_cap_change_24h: Option<Decimal>,
    pub circulating_supply: Option<Decimal>,
    pub total_supply: Option<Decimal>,
    pub max_supply: Option<Decimal>,
    pub ath_usd: Option<Decimal>,
    pub ath_date: Option<DateTime<Utc>>,
    pub atl_usd: Option<Decimal>,
    pub atl_date: Option<DateTime<Utc>>,
    pub last_updated: Option<DateTime<Utc>>,
    pub recorded_at: DateTime<Utc>,
}

/// Price history entry for charts
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PriceHistory {
    pub id: i64,
    pub coin_id: String,
    pub timestamp: DateTime<Utc>,
    pub price_usd: Option<Decimal>,
    pub market_cap_usd: Option<Decimal>,
    pub total_volume: Option<Decimal>,
}

/// OHLC candlestick data
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct OhlcData {
    pub id: i64,
    pub coin_id: String,
    pub timestamp: DateTime<Utc>,
    pub open: Option<Decimal>,
    pub high: Option<Decimal>,
    pub low: Option<Decimal>,
    pub close: Option<Decimal>,
    pub granularity: String,
}

/// OHLC response for API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OhlcPoint {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

/// Price point for historical charts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricePoint {
    pub timestamp: i64,
    pub price: f64,
    pub market_cap: Option<f64>,
    pub volume: Option<f64>,
}

/// Global market statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalData {
    pub total_market_cap: std::collections::HashMap<String, f64>,
    pub total_volume: std::collections::HashMap<String, f64>,
    pub market_cap_percentage: std::collections::HashMap<String, f64>,
    pub market_cap_change_percentage_24h_usd: f64,
    pub active_cryptocurrencies: i64,
    pub upcoming_icos: i64,
    pub ongoing_icos: i64,
    pub ended_icos: i64,
    pub markets: i64,
    pub updated_at: i64,
}

/// Trending coin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendingCoin {
    pub id: String,
    pub coin_id: i64,
    pub name: String,
    pub symbol: String,
    pub market_cap_rank: Option<i32>,
    pub thumb: String,
    pub small: String,
    pub large: String,
    pub slug: String,
    pub price_btc: f64,
    pub score: i32,
}

/// Search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub coins: Vec<SearchCoin>,
    pub exchanges: Vec<SearchExchange>,
    pub categories: Vec<SearchCategory>,
    pub nfts: Vec<SearchNft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchCoin {
    pub id: String,
    pub name: String,
    pub api_symbol: String,
    pub symbol: String,
    pub market_cap_rank: Option<i32>,
    pub thumb: String,
    pub large: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchExchange {
    pub id: String,
    pub name: String,
    pub market_type: String,
    pub thumb: String,
    pub large: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchCategory {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchNft {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub thumb: String,
}

/// Exchange information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exchange {
    pub id: String,
    pub name: String,
    pub year_established: Option<i32>,
    pub country: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub image: Option<String>,
    pub has_trading_incentive: Option<bool>,
    pub trust_score: Option<i32>,
    pub trust_score_rank: Option<i32>,
    pub trade_volume_24h_btc: Option<f64>,
    pub trade_volume_24h_btc_normalized: Option<f64>,
}

/// Simple price response for batch queries
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimplePrice {
    pub usd: Option<f64>,
    pub usd_market_cap: Option<f64>,
    pub usd_24h_vol: Option<f64>,
    pub usd_24h_change: Option<f64>,
    pub last_updated_at: Option<i64>,
}

/// CoinGecko API responses
#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoGlobalResponse {
    pub data: CoinGeckoGlobalData,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoGlobalData {
    pub active_cryptocurrencies: Option<i64>,
    pub upcoming_icos: Option<i64>,
    pub ongoing_icos: Option<i64>,
    pub ended_icos: Option<i64>,
    pub markets: Option<i64>,
    pub total_market_cap: Option<std::collections::HashMap<String, f64>>,
    pub total_volume: Option<std::collections::HashMap<String, f64>>,
    pub market_cap_percentage: Option<std::collections::HashMap<String, f64>>,
    pub market_cap_change_percentage_24h_usd: Option<f64>,
    pub updated_at: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoTrendingResponse {
    pub coins: Vec<CoinGeckoTrendingItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoTrendingItem {
    pub item: CoinGeckoTrendingCoin,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoTrendingCoin {
    pub id: String,
    pub coin_id: i64,
    pub name: String,
    pub symbol: String,
    pub market_cap_rank: Option<i32>,
    pub thumb: String,
    pub small: String,
    pub large: String,
    pub slug: String,
    pub price_btc: f64,
    pub score: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoSearchResponse {
    pub coins: Option<Vec<CoinGeckoSearchCoin>>,
    pub exchanges: Option<Vec<CoinGeckoSearchExchange>>,
    pub categories: Option<Vec<CoinGeckoSearchCategory>>,
    pub nfts: Option<Vec<CoinGeckoSearchNft>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoSearchCoin {
    pub id: String,
    pub name: String,
    pub api_symbol: String,
    pub symbol: String,
    pub market_cap_rank: Option<i32>,
    pub thumb: String,
    pub large: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoSearchExchange {
    pub id: String,
    pub name: String,
    pub market_type: String,
    pub thumb: String,
    pub large: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoSearchCategory {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoinGeckoSearchNft {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub thumb: String,
}

impl From<CoinGeckoGlobalData> for GlobalData {
    fn from(data: CoinGeckoGlobalData) -> Self {
        Self {
            total_market_cap: data.total_market_cap.unwrap_or_default(),
            total_volume: data.total_volume.unwrap_or_default(),
            market_cap_percentage: data.market_cap_percentage.unwrap_or_default(),
            market_cap_change_percentage_24h_usd: data.market_cap_change_percentage_24h_usd.unwrap_or_default(),
            active_cryptocurrencies: data.active_cryptocurrencies.unwrap_or_default(),
            upcoming_icos: data.upcoming_icos.unwrap_or_default(),
            ongoing_icos: data.ongoing_icos.unwrap_or_default(),
            ended_icos: data.ended_icos.unwrap_or_default(),
            markets: data.markets.unwrap_or_default(),
            updated_at: data.updated_at.unwrap_or_default(),
        }
    }
}

impl From<CoinGeckoTrendingCoin> for TrendingCoin {
    fn from(coin: CoinGeckoTrendingCoin) -> Self {
        Self {
            id: coin.id,
            coin_id: coin.coin_id,
            name: coin.name,
            symbol: coin.symbol,
            market_cap_rank: coin.market_cap_rank,
            thumb: coin.thumb,
            small: coin.small,
            large: coin.large,
            slug: coin.slug,
            price_btc: coin.price_btc,
            score: coin.score,
        }
    }
}

impl From<CoinGeckoSearchResponse> for SearchResult {
    fn from(resp: CoinGeckoSearchResponse) -> Self {
        Self {
            coins: resp.coins.unwrap_or_default().into_iter().map(|c| SearchCoin {
                id: c.id,
                name: c.name,
                api_symbol: c.api_symbol,
                symbol: c.symbol,
                market_cap_rank: c.market_cap_rank,
                thumb: c.thumb,
                large: c.large,
            }).collect(),
            exchanges: resp.exchanges.unwrap_or_default().into_iter().map(|e| SearchExchange {
                id: e.id,
                name: e.name,
                market_type: e.market_type,
                thumb: e.thumb,
                large: e.large,
            }).collect(),
            categories: resp.categories.unwrap_or_default().into_iter().map(|c| SearchCategory {
                id: c.id,
                name: c.name,
            }).collect(),
            nfts: resp.nfts.unwrap_or_default().into_iter().map(|n| SearchNft {
                id: n.id,
                name: n.name,
                symbol: n.symbol,
                thumb: n.thumb,
            }).collect(),
        }
    }
}
