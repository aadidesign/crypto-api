use crate::cache::{CacheClient, CacheKeys, CacheTTL};
use crate::external::CoinGeckoClient;
use crate::models::{
    CoinDetail, CoinGeckoDetail, CoinImage, CoinLinks, CoinSummary, MarketDataDetail,
    PriceData, DateData, ReposUrl, SearchResult, TrendingCoin,
};
use crate::repositories::CoinRepository;
use crate::utils::{AppError, AppResult};
use rust_decimal::Decimal;
use std::sync::Arc;
use tracing::{debug, instrument};

/// Service for coin-related business logic
pub struct CoinService {
    coingecko: Arc<CoinGeckoClient>,
    cache: Arc<CacheClient>,
    repo: CoinRepository,
}

impl CoinService {
    pub fn new(
        coingecko: Arc<CoinGeckoClient>,
        cache: Arc<CacheClient>,
        repo: CoinRepository,
    ) -> Self {
        Self {
            coingecko,
            cache,
            repo,
        }
    }

    /// Get list of coins with market data
    #[instrument(skip(self))]
    pub async fn get_coins_list(
        &self,
        page: u32,
        per_page: u32,
        order: &str,
        sparkline: bool,
        price_change_percentage: Option<&str>,
    ) -> AppResult<Vec<CoinSummary>> {
        let cache_key = CacheKeys::coins_list(page, per_page, order);

        // Try cache first
        if let Some(cached) = self.cache.get::<Vec<CoinSummary>>(&cache_key).await? {
            return Ok(cached);
        }

        // Fetch from CoinGecko
        let coins = self
            .coingecko
            .get_coins_markets("usd", page, per_page, order, sparkline, price_change_percentage)
            .await?;

        let summaries: Vec<CoinSummary> = coins.into_iter().map(|c| c.into()).collect();

        // Cache the result
        self.cache
            .set_with_ttl(&cache_key, &summaries, CacheTTL::COINS_LIST)
            .await?;

        Ok(summaries)
    }

    /// Get detailed coin information
    #[instrument(skip(self))]
    pub async fn get_coin_detail(&self, id: &str) -> AppResult<CoinDetail> {
        let cache_key = CacheKeys::coin_detail(id);

        // Try cache first
        if let Some(cached) = self.cache.get::<CoinDetail>(&cache_key).await? {
            return Ok(cached);
        }

        // Fetch from CoinGecko
        let detail = self.coingecko.get_coin_detail(id).await?;

        let coin_detail = self.transform_coin_detail(detail)?;

        // Cache the result
        self.cache
            .set_with_ttl(&cache_key, &coin_detail, CacheTTL::COIN_DETAIL)
            .await?;

        Ok(coin_detail)
    }

    /// Transform CoinGecko detail to our model
    fn transform_coin_detail(&self, detail: CoinGeckoDetail) -> AppResult<CoinDetail> {
        let description = detail
            .description
            .and_then(|d| d.get("en").cloned());

        let links = detail.links.map(|l| CoinLinks {
            homepage: l.homepage.unwrap_or_default(),
            blockchain_site: l.blockchain_site.unwrap_or_default(),
            official_forum_url: l.official_forum_url.unwrap_or_default(),
            chat_url: l.chat_url.unwrap_or_default(),
            announcement_url: l.announcement_url.unwrap_or_default(),
            twitter_screen_name: l.twitter_screen_name,
            facebook_username: l.facebook_username,
            telegram_channel_identifier: l.telegram_channel_identifier,
            subreddit_url: l.subreddit_url,
            repos_url: l.repos_url.map(|r| ReposUrl {
                github: r.github.unwrap_or_default(),
                bitbucket: r.bitbucket.unwrap_or_default(),
            }).unwrap_or_else(|| ReposUrl {
                github: vec![],
                bitbucket: vec![],
            }),
        }).unwrap_or_else(|| CoinLinks {
            homepage: vec![],
            blockchain_site: vec![],
            official_forum_url: vec![],
            chat_url: vec![],
            announcement_url: vec![],
            twitter_screen_name: None,
            facebook_username: None,
            telegram_channel_identifier: None,
            subreddit_url: None,
            repos_url: ReposUrl {
                github: vec![],
                bitbucket: vec![],
            },
        });

        let image = detail.image.map(|i| CoinImage {
            thumb: i.thumb,
            small: i.small,
            large: i.large,
        }).unwrap_or_else(|| CoinImage {
            thumb: None,
            small: None,
            large: None,
        });

        let market_data = detail.market_data.map(|md| {
            MarketDataDetail {
                current_price: extract_price_data(&md.current_price),
                market_cap: extract_price_data(&md.market_cap),
                market_cap_rank: md.market_cap_rank,
                fully_diluted_valuation: extract_price_data(&md.fully_diluted_valuation),
                total_volume: extract_price_data(&md.total_volume),
                high_24h: extract_price_data(&md.high_24h),
                low_24h: extract_price_data(&md.low_24h),
                price_change_24h: md.price_change_24h.map(to_decimal),
                price_change_percentage_24h: md.price_change_percentage_24h.map(to_decimal),
                price_change_percentage_7d: md.price_change_percentage_7d.map(to_decimal),
                price_change_percentage_14d: md.price_change_percentage_14d.map(to_decimal),
                price_change_percentage_30d: md.price_change_percentage_30d.map(to_decimal),
                price_change_percentage_60d: md.price_change_percentage_60d.map(to_decimal),
                price_change_percentage_200d: md.price_change_percentage_200d.map(to_decimal),
                price_change_percentage_1y: md.price_change_percentage_1y.map(to_decimal),
                market_cap_change_24h: md.market_cap_change_24h.map(to_decimal),
                market_cap_change_percentage_24h: md.market_cap_change_percentage_24h.map(to_decimal),
                circulating_supply: md.circulating_supply.map(to_decimal),
                total_supply: md.total_supply.map(to_decimal),
                max_supply: md.max_supply.map(to_decimal),
                ath: extract_price_data(&md.ath),
                ath_change_percentage: extract_price_data(&md.ath_change_percentage),
                ath_date: extract_date_data(&md.ath_date),
                atl: extract_price_data(&md.atl),
                atl_change_percentage: extract_price_data(&md.atl_change_percentage),
                atl_date: extract_date_data(&md.atl_date),
                last_updated: chrono::Utc::now(),
            }
        });

        let platforms = detail
            .platforms
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(k, v)| v.map(|addr| (k, addr)))
            .collect();

        Ok(CoinDetail {
            id: detail.id,
            symbol: detail.symbol,
            name: detail.name,
            image,
            description,
            links,
            genesis_date: detail.genesis_date,
            hashing_algorithm: detail.hashing_algorithm,
            categories: detail.categories.unwrap_or_default(),
            platforms,
            market_data,
            last_updated: chrono::Utc::now(),
        })
    }

    /// Get trending coins
    #[instrument(skip(self))]
    pub async fn get_trending(&self) -> AppResult<Vec<TrendingCoin>> {
        let cache_key = CacheKeys::trending();

        self.cache
            .get_or_set(&cache_key, CacheTTL::TRENDING, || async {
                self.coingecko.get_trending().await
            })
            .await
    }

    /// Search for coins
    #[instrument(skip(self))]
    pub async fn search(&self, query: &str) -> AppResult<SearchResult> {
        let cache_key = CacheKeys::search(query);

        self.cache
            .get_or_set(&cache_key, CacheTTL::SEARCH, || async {
                self.coingecko.search(query).await
            })
            .await
    }
}

fn extract_price_data(data: &Option<std::collections::HashMap<String, f64>>) -> PriceData {
    data.as_ref().map(|d| PriceData {
        usd: d.get("usd").copied().map(to_decimal),
        eur: d.get("eur").copied().map(to_decimal),
        gbp: d.get("gbp").copied().map(to_decimal),
        btc: d.get("btc").copied().map(to_decimal),
        eth: d.get("eth").copied().map(to_decimal),
    }).unwrap_or_default()
}

fn extract_date_data(data: &Option<std::collections::HashMap<String, String>>) -> DateData {
    data.as_ref().map(|d| DateData {
        usd: d.get("usd").cloned(),
        eur: d.get("eur").cloned(),
        gbp: d.get("gbp").cloned(),
        btc: d.get("btc").cloned(),
        eth: d.get("eth").cloned(),
    }).unwrap_or_default()
}

fn to_decimal(value: f64) -> Decimal {
    Decimal::from_f64_retain(value).unwrap_or_default()
}
