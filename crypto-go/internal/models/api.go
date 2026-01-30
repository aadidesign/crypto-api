package models

import "time"

// APIResponse is the standard API response wrapper
type APIResponse struct {
	Success bool         `json:"success"`
	Data    interface{}  `json:"data,omitempty"`
	Error   *APIError    `json:"error,omitempty"`
	Meta    *ResponseMeta `json:"meta,omitempty"`
}

// APIError represents an API error
type APIError struct {
	Code    string  `json:"code"`
	Message string  `json:"message"`
	Details *string `json:"details,omitempty"`
}

// ResponseMeta holds pagination metadata
type ResponseMeta struct {
	Page       *uint32 `json:"page,omitempty"`
	PerPage    *uint32 `json:"per_page,omitempty"`
	Total      *uint64 `json:"total,omitempty"`
	TotalPages *uint32 `json:"total_pages,omitempty"`
}

// NewSuccessResponse creates a success response
func NewSuccessResponse(data interface{}) APIResponse {
	return APIResponse{
		Success: true,
		Data:    data,
	}
}

// NewSuccessResponseWithMeta creates a success response with metadata
func NewSuccessResponseWithMeta(data interface{}, meta ResponseMeta) APIResponse {
	return APIResponse{
		Success: true,
		Data:    data,
		Meta:    &meta,
	}
}

// NewErrorResponse creates an error response
func NewErrorResponse(code, message string) APIResponse {
	return APIResponse{
		Success: false,
		Error: &APIError{
			Code:    code,
			Message: message,
		},
	}
}

// NewErrorResponseWithDetails creates an error response with details
func NewErrorResponseWithDetails(code, message, details string) APIResponse {
	return APIResponse{
		Success: false,
		Error: &APIError{
			Code:    code,
			Message: message,
			Details: &details,
		},
	}
}

// PaginatedMeta creates pagination metadata
func PaginatedMeta(page, perPage uint32, total uint64) ResponseMeta {
	totalPages := uint32((total + uint64(perPage) - 1) / uint64(perPage))
	return ResponseMeta{
		Page:       &page,
		PerPage:    &perPage,
		Total:      &total,
		TotalPages: &totalPages,
	}
}

// HealthResponse represents health check response
type HealthResponse struct {
	Status       string           `json:"status"`
	Version      string           `json:"version"`
	Timestamp    time.Time        `json:"timestamp"`
	Dependencies DependencyHealth `json:"dependencies"`
}

// DependencyHealth holds health status of dependencies
type DependencyHealth struct {
	Database  ServiceHealth `json:"database"`
	Redis     ServiceHealth `json:"redis"`
	CoinGecko ServiceHealth `json:"coingecko"`
}

// ServiceHealth represents health of a single service
type ServiceHealth struct {
	Status    string  `json:"status"`
	LatencyMs *uint64 `json:"latency_ms,omitempty"`
	Error     *string `json:"error,omitempty"`
}

// NewHealthyService creates a healthy service status
func NewHealthyService(latencyMs uint64) ServiceHealth {
	return ServiceHealth{
		Status:    "healthy",
		LatencyMs: &latencyMs,
	}
}

// NewUnhealthyService creates an unhealthy service status
func NewUnhealthyService(err string) ServiceHealth {
	return ServiceHealth{
		Status: "unhealthy",
		Error:  &err,
	}
}

// WSMessage represents a WebSocket message
type WSMessage struct {
	Type string      `json:"type"`
	Data interface{} `json:"data,omitempty"`
}

// WSSubscribeMessage represents a subscribe message
type WSSubscribeMessage struct {
	Coins []string `json:"coins"`
}

// WSPriceUpdate represents a price update message
type WSPriceUpdate struct {
	CoinID         string   `json:"coin_id"`
	Symbol         string   `json:"symbol"`
	PriceUSD       float64  `json:"price_usd"`
	PriceChange24h *float64 `json:"price_change_24h,omitempty"`
	MarketCap      *float64 `json:"market_cap,omitempty"`
	Volume24h      *float64 `json:"volume_24h,omitempty"`
	Timestamp      int64    `json:"timestamp"`
}

// CoinListQuery represents query parameters for coin list
type CoinListQuery struct {
	PerPage               uint32  `form:"per_page" binding:"omitempty,min=1,max=250"`
	Page                  uint32  `form:"page" binding:"omitempty,min=1"`
	Order                 string  `form:"order" binding:"omitempty,oneof=market_cap_desc market_cap_asc volume_desc volume_asc id_asc id_desc"`
	Sparkline             bool    `form:"sparkline"`
	PriceChangePercentage string  `form:"price_change_percentage"`
	Category              string  `form:"category"`
}

// HistoryQuery represents query parameters for history
type HistoryQuery struct {
	Days     uint32  `form:"days" binding:"omitempty,min=1,max=365"`
	Interval string  `form:"interval"`
}

// OHLCQuery represents query parameters for OHLC
type OHLCQuery struct {
	Days uint32 `form:"days" binding:"omitempty"`
}

// SimplePriceQuery represents query parameters for simple price
type SimplePriceQuery struct {
	IDs                   string `form:"ids" binding:"required"`
	VSCurrencies          string `form:"vs_currencies"`
	IncludeMarketCap      bool   `form:"include_market_cap"`
	Include24hrVol        bool   `form:"include_24hr_vol"`
	Include24hrChange     bool   `form:"include_24hr_change"`
	IncludeLastUpdatedAt  bool   `form:"include_last_updated_at"`
}

// SearchQuery represents query parameters for search
type SearchQuery struct {
	Query string `form:"query" binding:"required,min=1,max=100"`
}

// ExchangeQuery represents query parameters for exchanges
type ExchangeQuery struct {
	PerPage uint32 `form:"per_page" binding:"omitempty,min=1,max=250"`
	Page    uint32 `form:"page" binding:"omitempty,min=1"`
}
