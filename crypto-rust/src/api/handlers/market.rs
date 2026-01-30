use crate::api::handlers::health::AppState;
use crate::models::api::{
    ApiResponse, ExchangeQuery, HistoryQuery, OhlcQuery, ResponseMeta, SimplePriceQuery,
};
use crate::models::{Exchange, GlobalData, OhlcPoint, PricePoint, SimplePrice};
use crate::utils::AppError;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use std::collections::HashMap;
use validator::Validate;

/// Get simple prices for multiple coins
/// GET /api/v1/prices?ids=bitcoin,ethereum
pub async fn get_simple_prices(
    State(state): State<AppState>,
    Query(query): Query<SimplePriceQuery>,
) -> Result<Json<ApiResponse<HashMap<String, SimplePrice>>>, AppError> {
    if let Err(e) = query.validate() {
        return Err(AppError::Validation(e.to_string()));
    }

    let prices = state
        .market_service
        .get_simple_prices(
            &query.ids,
            query.include_market_cap.unwrap_or(false),
            query.include_24hr_vol.unwrap_or(false),
            query.include_24hr_change.unwrap_or(false),
        )
        .await?;

    Ok(Json(ApiResponse::success(prices)))
}

/// Get market data for a specific coin
/// GET /api/v1/coins/:id/market
pub async fn get_coin_market(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<HashMap<String, SimplePrice>>>, AppError> {
    let prices = state
        .market_service
        .get_simple_prices(&id, true, true, true)
        .await?;

    Ok(Json(ApiResponse::success(prices)))
}

/// Get historical price data for a coin
/// GET /api/v1/coins/:id/history?days=7
pub async fn get_price_history(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<ApiResponse<Vec<PricePoint>>>, AppError> {
    if let Err(e) = query.validate() {
        return Err(AppError::Validation(e.to_string()));
    }

    let days = query.days.unwrap_or(7);
    let history = state
        .market_service
        .get_price_history(&id, days, query.interval.as_deref())
        .await?;

    Ok(Json(ApiResponse::success(history)))
}

/// Get OHLC candlestick data
/// GET /api/v1/coins/:id/ohlc?days=7
pub async fn get_ohlc(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<OhlcQuery>,
) -> Result<Json<ApiResponse<Vec<OhlcPoint>>>, AppError> {
    if let Err(e) = query.validate() {
        return Err(AppError::Validation(e.to_string()));
    }

    let days = query.days.unwrap_or(7);
    let ohlc = state.market_service.get_ohlc(&id, days).await?;

    Ok(Json(ApiResponse::success(ohlc)))
}

/// Get global market statistics
/// GET /api/v1/global
pub async fn get_global(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<GlobalData>>, AppError> {
    let global = state.market_service.get_global().await?;
    Ok(Json(ApiResponse::success(global)))
}

/// Get exchanges list
/// GET /api/v1/exchanges
pub async fn get_exchanges(
    State(state): State<AppState>,
    Query(query): Query<ExchangeQuery>,
) -> Result<Json<ApiResponse<Vec<Exchange>>>, AppError> {
    if let Err(e) = query.validate() {
        return Err(AppError::Validation(e.to_string()));
    }

    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(100);

    let exchanges = state.market_service.get_exchanges(page, per_page).await?;

    let meta = ResponseMeta::paginated(page, per_page, (page as u64) * (per_page as u64));

    Ok(Json(ApiResponse::success_with_meta(exchanges, meta)))
}
