use crate::models::Coin;
use crate::utils::{AppError, AppResult};
use chrono::Utc;
use sqlx::PgPool;
use std::collections::HashMap;
use tracing::instrument;

/// Repository for coin database operations
#[derive(Clone)]
pub struct CoinRepository {
    pool: PgPool,
}

impl CoinRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Get a coin by ID
    #[instrument(skip(self))]
    pub async fn get_by_id(&self, id: &str) -> AppResult<Option<Coin>> {
        let coin = sqlx::query_as::<_, Coin>(
            r#"
            SELECT id, symbol, name, image_url, description, homepage_url,
                   github_url, twitter_handle, reddit_url, genesis_date,
                   hashing_algorithm, categories, platforms, created_at, updated_at
            FROM coins
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(coin)
    }

    /// Get multiple coins by IDs
    #[instrument(skip(self, ids))]
    pub async fn get_by_ids(&self, ids: &[String]) -> AppResult<Vec<Coin>> {
        let coins = sqlx::query_as::<_, Coin>(
            r#"
            SELECT id, symbol, name, image_url, description, homepage_url,
                   github_url, twitter_handle, reddit_url, genesis_date,
                   hashing_algorithm, categories, platforms, created_at, updated_at
            FROM coins
            WHERE id = ANY($1)
            "#,
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await?;

        Ok(coins)
    }

    /// Insert or update a coin
    #[instrument(skip(self))]
    pub async fn upsert(&self, coin: &Coin) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO coins (
                id, symbol, name, image_url, description, homepage_url,
                github_url, twitter_handle, reddit_url, genesis_date,
                hashing_algorithm, categories, platforms, created_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            ON CONFLICT (id) DO UPDATE SET
                symbol = EXCLUDED.symbol,
                name = EXCLUDED.name,
                image_url = EXCLUDED.image_url,
                description = EXCLUDED.description,
                homepage_url = EXCLUDED.homepage_url,
                github_url = EXCLUDED.github_url,
                twitter_handle = EXCLUDED.twitter_handle,
                reddit_url = EXCLUDED.reddit_url,
                genesis_date = EXCLUDED.genesis_date,
                hashing_algorithm = EXCLUDED.hashing_algorithm,
                categories = EXCLUDED.categories,
                platforms = EXCLUDED.platforms,
                updated_at = NOW()
            "#,
        )
        .bind(&coin.id)
        .bind(&coin.symbol)
        .bind(&coin.name)
        .bind(&coin.image_url)
        .bind(&coin.description)
        .bind(&coin.homepage_url)
        .bind(&coin.github_url)
        .bind(&coin.twitter_handle)
        .bind(&coin.reddit_url)
        .bind(&coin.genesis_date)
        .bind(&coin.hashing_algorithm)
        .bind(&coin.categories)
        .bind(&coin.platforms)
        .bind(&coin.created_at)
        .bind(Utc::now())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Search coins by name or symbol
    #[instrument(skip(self))]
    pub async fn search(&self, query: &str, limit: i64) -> AppResult<Vec<Coin>> {
        let search_pattern = format!("%{}%", query.to_lowercase());

        let coins = sqlx::query_as::<_, Coin>(
            r#"
            SELECT id, symbol, name, image_url, description, homepage_url,
                   github_url, twitter_handle, reddit_url, genesis_date,
                   hashing_algorithm, categories, platforms, created_at, updated_at
            FROM coins
            WHERE LOWER(name) LIKE $1 OR LOWER(symbol) LIKE $1
            ORDER BY
                CASE
                    WHEN LOWER(symbol) = $2 THEN 1
                    WHEN LOWER(name) = $2 THEN 2
                    ELSE 3
                END,
                name
            LIMIT $3
            "#,
        )
        .bind(&search_pattern)
        .bind(&query.to_lowercase())
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(coins)
    }

    /// Get total count of coins
    #[instrument(skip(self))]
    pub async fn count(&self) -> AppResult<i64> {
        let result: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM coins")
            .fetch_one(&self.pool)
            .await?;

        Ok(result.0)
    }

    /// Delete a coin by ID
    #[instrument(skip(self))]
    pub async fn delete(&self, id: &str) -> AppResult<bool> {
        let result = sqlx::query("DELETE FROM coins WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    /// Get all coin IDs
    #[instrument(skip(self))]
    pub async fn get_all_ids(&self) -> AppResult<Vec<String>> {
        let ids: Vec<(String,)> = sqlx::query_as("SELECT id FROM coins ORDER BY id")
            .fetch_all(&self.pool)
            .await?;

        Ok(ids.into_iter().map(|(id,)| id).collect())
    }
}
