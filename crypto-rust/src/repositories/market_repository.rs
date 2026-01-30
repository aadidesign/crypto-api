use crate::models::{MarketData, OhlcData, PriceHistory};
use crate::utils::AppResult;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use tracing::instrument;

/// Repository for market data database operations
#[derive(Clone)]
pub struct MarketRepository {
    pool: PgPool,
}

impl MarketRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get the latest market data for a coin
    #[instrument(skip(self))]
    pub async fn get_latest(&self, coin_id: &str) -> AppResult<Option<MarketData>> {
        let market = sqlx::query_as::<_, MarketData>(
            r#"
            SELECT id, coin_id, price_usd, price_btc, market_cap_usd, market_cap_rank,
                   fully_diluted_valuation, total_volume_24h, high_24h, low_24h,
                   price_change_24h, price_change_percentage_24h, price_change_percentage_7d,
                   price_change_percentage_30d, market_cap_change_24h, circulating_supply,
                   total_supply, max_supply, ath_usd, ath_date, atl_usd, atl_date,
                   last_updated, recorded_at
            FROM market_data
            WHERE coin_id = $1
            ORDER BY recorded_at DESC
            LIMIT 1
            "#,
        )
        .bind(coin_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(market)
    }

    /// Insert market data
    #[instrument(skip(self))]
    pub async fn insert(&self, market: &MarketData) -> AppResult<i64> {
        let result: (i64,) = sqlx::query_as(
            r#"
            INSERT INTO market_data (
                coin_id, price_usd, price_btc, market_cap_usd, market_cap_rank,
                fully_diluted_valuation, total_volume_24h, high_24h, low_24h,
                price_change_24h, price_change_percentage_24h, price_change_percentage_7d,
                price_change_percentage_30d, market_cap_change_24h, circulating_supply,
                total_supply, max_supply, ath_usd, ath_date, atl_usd, atl_date,
                last_updated, recorded_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
            RETURNING id
            "#,
        )
        .bind(&market.coin_id)
        .bind(&market.price_usd)
        .bind(&market.price_btc)
        .bind(&market.market_cap_usd)
        .bind(&market.market_cap_rank)
        .bind(&market.fully_diluted_valuation)
        .bind(&market.total_volume_24h)
        .bind(&market.high_24h)
        .bind(&market.low_24h)
        .bind(&market.price_change_24h)
        .bind(&market.price_change_percentage_24h)
        .bind(&market.price_change_percentage_7d)
        .bind(&market.price_change_percentage_30d)
        .bind(&market.market_cap_change_24h)
        .bind(&market.circulating_supply)
        .bind(&market.total_supply)
        .bind(&market.max_supply)
        .bind(&market.ath_usd)
        .bind(&market.ath_date)
        .bind(&market.atl_usd)
        .bind(&market.atl_date)
        .bind(&market.last_updated)
        .bind(&market.recorded_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(result.0)
    }

    /// Get price history for a coin within a time range
    #[instrument(skip(self))]
    pub async fn get_price_history(
        &self,
        coin_id: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> AppResult<Vec<PriceHistory>> {
        let history = sqlx::query_as::<_, PriceHistory>(
            r#"
            SELECT id, coin_id, timestamp, price_usd, market_cap_usd, total_volume
            FROM price_history
            WHERE coin_id = $1 AND timestamp >= $2 AND timestamp <= $3
            ORDER BY timestamp ASC
            "#,
        )
        .bind(coin_id)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await?;

        Ok(history)
    }

    /// Insert price history point
    #[instrument(skip(self))]
    pub async fn insert_price_history(&self, history: &PriceHistory) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO price_history (coin_id, timestamp, price_usd, market_cap_usd, total_volume)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (coin_id, timestamp) DO UPDATE SET
                price_usd = EXCLUDED.price_usd,
                market_cap_usd = EXCLUDED.market_cap_usd,
                total_volume = EXCLUDED.total_volume
            "#,
        )
        .bind(&history.coin_id)
        .bind(&history.timestamp)
        .bind(&history.price_usd)
        .bind(&history.market_cap_usd)
        .bind(&history.total_volume)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Insert multiple price history points
    #[instrument(skip(self, history))]
    pub async fn insert_price_history_batch(&self, history: &[PriceHistory]) -> AppResult<()> {
        if history.is_empty() {
            return Ok(());
        }

        // Use a transaction for batch insert
        let mut tx = self.pool.begin().await?;

        for h in history {
            sqlx::query(
                r#"
                INSERT INTO price_history (coin_id, timestamp, price_usd, market_cap_usd, total_volume)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (coin_id, timestamp) DO UPDATE SET
                    price_usd = EXCLUDED.price_usd,
                    market_cap_usd = EXCLUDED.market_cap_usd,
                    total_volume = EXCLUDED.total_volume
                "#,
            )
            .bind(&h.coin_id)
            .bind(&h.timestamp)
            .bind(&h.price_usd)
            .bind(&h.market_cap_usd)
            .bind(&h.total_volume)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    /// Get OHLC data for a coin
    #[instrument(skip(self))]
    pub async fn get_ohlc(
        &self,
        coin_id: &str,
        granularity: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> AppResult<Vec<OhlcData>> {
        let ohlc = sqlx::query_as::<_, OhlcData>(
            r#"
            SELECT id, coin_id, timestamp, open, high, low, close, granularity
            FROM ohlc_data
            WHERE coin_id = $1 AND granularity = $2 AND timestamp >= $3 AND timestamp <= $4
            ORDER BY timestamp ASC
            "#,
        )
        .bind(coin_id)
        .bind(granularity)
        .bind(from)
        .bind(to)
        .fetch_all(&self.pool)
        .await?;

        Ok(ohlc)
    }

    /// Insert OHLC data point
    #[instrument(skip(self))]
    pub async fn insert_ohlc(&self, ohlc: &OhlcData) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO ohlc_data (coin_id, timestamp, open, high, low, close, granularity)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (coin_id, timestamp, granularity) DO UPDATE SET
                open = EXCLUDED.open,
                high = EXCLUDED.high,
                low = EXCLUDED.low,
                close = EXCLUDED.close
            "#,
        )
        .bind(&ohlc.coin_id)
        .bind(&ohlc.timestamp)
        .bind(&ohlc.open)
        .bind(&ohlc.high)
        .bind(&ohlc.low)
        .bind(&ohlc.close)
        .bind(&ohlc.granularity)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Delete old market data (cleanup job)
    #[instrument(skip(self))]
    pub async fn cleanup_old_data(&self, older_than: DateTime<Utc>) -> AppResult<u64> {
        let result = sqlx::query("DELETE FROM market_data WHERE recorded_at < $1")
            .bind(older_than)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }

    /// Health check - simple query
    #[instrument(skip(self))]
    pub async fn ping(&self) -> AppResult<u64> {
        let start = std::time::Instant::now();
        let _: (i32,) = sqlx::query_as("SELECT 1")
            .fetch_one(&self.pool)
            .await?;
        Ok(start.elapsed().as_millis() as u64)
    }
}
