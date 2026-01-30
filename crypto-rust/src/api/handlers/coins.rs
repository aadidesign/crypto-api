use crate::api::handlers::health::AppState;
use crate::models::api::{ApiResponse, CoinListQuery, ResponseMeta, SearchQuery};
use crate::models::{CoinDetail, CoinSummary, SearchResult, TrendingCoin};
use crate::utils::AppError;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use validator::Validate;

/// List all coins with market data
/// GET /api/v1/coins
pub async fn list_coins(
    State(state): State<AppState>,
    Query(query): Query<CoinListQuery>,
) -> Result<Json<ApiResponse<Vec<CoinSummary>>>, AppError> {
    // Validate query parameters
    if let Err(e) = query.validate() {
        return Err(AppError::Validation(e.to_string()));
    }

    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(100);
    let order = query
        .order
        .as_ref()
        .map(|o| o.to_string())
        .unwrap_or_else(|| "market_cap_desc".to_string());
    let sparkline = query.sparkline.unwrap_or(false);

    let coins = state
        .coin_service
        .get_coins_list(
            page,
            per_page,
            &order,
            sparkline,
            query.price_change_percentage.as_deref(),
        )
        .await?;

    // Note: CoinGecko doesn't provide total count in free API
    // For production, you might want to maintain this in your database
    let meta = ResponseMeta::paginated(page, per_page, (page as u64) * (per_page as u64));

    Ok(Json(ApiResponse::success_with_meta(coins, meta)))
}

/// Get detailed coin information
/// GET /api/v1/coins/:id
pub async fn get_coin(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<CoinDetail>>, AppError> {
    let coin = state.coin_service.get_coin_detail(&id).await?;
    Ok(Json(ApiResponse::success(coin)))
}

/// Get trending coins
/// GET /api/v1/trending
pub async fn get_trending(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<TrendingCoin>>>, AppError> {
    let trending = state.coin_service.get_trending().await?;
    Ok(Json(ApiResponse::success(trending)))
}

/// Search for coins, exchanges, categories
/// GET /api/v1/search
pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<ApiResponse<SearchResult>>, AppError> {
    if let Err(e) = query.validate() {
        return Err(AppError::Validation(e.to_string()));
    }

    let results = state.coin_service.search(&query.query).await?;
    Ok(Json(ApiResponse::success(results)))
}
