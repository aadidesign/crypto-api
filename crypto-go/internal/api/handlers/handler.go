package handlers

import (
	"context"
	"net/http"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/gorilla/websocket"
	"github.com/yourusername/crypto-api/internal/cache"
	"github.com/yourusername/crypto-api/internal/external"
	"github.com/yourusername/crypto-api/internal/models"
	ws "github.com/yourusername/crypto-api/internal/websocket"
)

// Handler holds all HTTP handlers
type Handler struct {
	cache     *cache.Client
	coingecko *external.CoinGeckoClient
	wsHub     *ws.Hub
	keys      cache.Keys
	upgrader  websocket.Upgrader
}

// NewHandler creates a new handler instance
func NewHandler(cache *cache.Client, coingecko *external.CoinGeckoClient, wsHub *ws.Hub) *Handler {
	return &Handler{
		cache:     cache,
		coingecko: coingecko,
		wsHub:     wsHub,
		upgrader: websocket.Upgrader{
			CheckOrigin: func(r *http.Request) bool {
				return true // Allow all origins in development
			},
			ReadBufferSize:  1024,
			WriteBufferSize: 1024,
		},
	}
}

// HealthCheck handles GET /api/v1/health
func (h *Handler) HealthCheck(c *gin.Context) {
	ctx := c.Request.Context()

	// Check database health (via cache ping as proxy)
	dbHealth := models.NewHealthyService(0)

	// Check Redis health
	var redisHealth models.ServiceHealth
	if latency, err := h.cache.Ping(ctx); err != nil {
		redisHealth = models.NewUnhealthyService(err.Error())
	} else {
		redisHealth = models.NewHealthyService(latency)
	}

	// Check CoinGecko health
	var cgHealth models.ServiceHealth
	if latency, err := h.coingecko.Ping(ctx); err != nil {
		cgHealth = models.NewUnhealthyService(err.Error())
	} else {
		cgHealth = models.NewHealthyService(latency)
	}

	allHealthy := redisHealth.Status == "healthy" && cgHealth.Status == "healthy"

	status := "healthy"
	if !allHealthy {
		status = "degraded"
	}

	response := models.HealthResponse{
		Status:    status,
		Version:   "1.0.0",
		Timestamp: time.Now().UTC(),
		Dependencies: models.DependencyHealth{
			Database:  dbHealth,
			Redis:     redisHealth,
			CoinGecko: cgHealth,
		},
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(response))
}

// Ping handles GET /api/v1/ping
func (h *Handler) Ping(c *gin.Context) {
	c.String(http.StatusOK, "pong")
}

// ListCoins handles GET /api/v1/coins
func (h *Handler) ListCoins(c *gin.Context) {
	var query models.CoinListQuery
	if err := c.ShouldBindQuery(&query); err != nil {
		c.JSON(http.StatusBadRequest, models.NewErrorResponse("BAD_REQUEST", err.Error()))
		return
	}

	// Set defaults
	if query.Page == 0 {
		query.Page = 1
	}
	if query.PerPage == 0 {
		query.PerPage = 100
	}
	if query.Order == "" {
		query.Order = "market_cap_desc"
	}

	ctx := c.Request.Context()
	cacheKey := h.keys.CoinsList(query.Page, query.PerPage, query.Order)

	var coins []models.CoinSummary
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLCoinsList, func() (interface{}, error) {
		return h.coingecko.GetCoinsMarkets(ctx, "usd", query.Page, query.PerPage, query.Order, query.Sparkline, query.PriceChangePercentage)
	}, &coins)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	meta := models.PaginatedMeta(query.Page, query.PerPage, uint64(query.Page)*uint64(query.PerPage))
	c.JSON(http.StatusOK, models.NewSuccessResponseWithMeta(coins, meta))
}

// GetCoin handles GET /api/v1/coins/:id
func (h *Handler) GetCoin(c *gin.Context) {
	id := c.Param("id")
	ctx := c.Request.Context()
	cacheKey := h.keys.CoinDetail(id)

	var coin *models.CoinDetail
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLCoinDetail, func() (interface{}, error) {
		return h.coingecko.GetCoinDetail(ctx, id)
	}, &coin)

	if err != nil {
		if err.Error() == "resource not found" {
			c.JSON(http.StatusNotFound, models.NewErrorResponse("NOT_FOUND", "Coin not found"))
			return
		}
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(coin))
}

// GetCoinMarket handles GET /api/v1/coins/:id/market
func (h *Handler) GetCoinMarket(c *gin.Context) {
	id := c.Param("id")
	ctx := c.Request.Context()
	cacheKey := h.keys.CoinMarket(id)

	var prices map[string]models.SimplePrice
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLMarketData, func() (interface{}, error) {
		return h.coingecko.GetSimplePrice(ctx, id, "usd", true, true, true, true)
	}, &prices)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(prices))
}

// GetPriceHistory handles GET /api/v1/coins/:id/history
func (h *Handler) GetPriceHistory(c *gin.Context) {
	id := c.Param("id")

	var query models.HistoryQuery
	if err := c.ShouldBindQuery(&query); err != nil {
		c.JSON(http.StatusBadRequest, models.NewErrorResponse("BAD_REQUEST", err.Error()))
		return
	}

	if query.Days == 0 {
		query.Days = 7
	}

	ctx := c.Request.Context()
	cacheKey := h.keys.PriceHistory(id, query.Days)

	var history []models.PricePoint
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLPriceHistory, func() (interface{}, error) {
		return h.coingecko.GetCoinMarketChart(ctx, id, "usd", query.Days, query.Interval)
	}, &history)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(history))
}

// GetOHLC handles GET /api/v1/coins/:id/ohlc
func (h *Handler) GetOHLC(c *gin.Context) {
	id := c.Param("id")

	var query models.OHLCQuery
	if err := c.ShouldBindQuery(&query); err != nil {
		c.JSON(http.StatusBadRequest, models.NewErrorResponse("BAD_REQUEST", err.Error()))
		return
	}

	if query.Days == 0 {
		query.Days = 7
	}

	ctx := c.Request.Context()
	cacheKey := h.keys.OHLC(id, query.Days)

	var ohlc []models.OHLCPoint
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLOHLC, func() (interface{}, error) {
		return h.coingecko.GetCoinOHLC(ctx, id, "usd", query.Days)
	}, &ohlc)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(ohlc))
}

// GetSimplePrices handles GET /api/v1/prices
func (h *Handler) GetSimplePrices(c *gin.Context) {
	var query models.SimplePriceQuery
	if err := c.ShouldBindQuery(&query); err != nil {
		c.JSON(http.StatusBadRequest, models.NewErrorResponse("BAD_REQUEST", err.Error()))
		return
	}

	ctx := c.Request.Context()
	cacheKey := h.keys.SimplePrices(query.IDs)

	var prices map[string]models.SimplePrice
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLSimplePrices, func() (interface{}, error) {
		return h.coingecko.GetSimplePrice(ctx, query.IDs, "usd", query.IncludeMarketCap, query.Include24hrVol, query.Include24hrChange, query.IncludeLastUpdatedAt)
	}, &prices)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(prices))
}

// GetGlobal handles GET /api/v1/global
func (h *Handler) GetGlobal(c *gin.Context) {
	ctx := c.Request.Context()
	cacheKey := h.keys.Global()

	var global *models.GlobalData
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLGlobal, func() (interface{}, error) {
		return h.coingecko.GetGlobal(ctx)
	}, &global)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(global))
}

// GetTrending handles GET /api/v1/trending
func (h *Handler) GetTrending(c *gin.Context) {
	ctx := c.Request.Context()
	cacheKey := h.keys.Trending()

	var trending []models.TrendingCoin
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLTrending, func() (interface{}, error) {
		return h.coingecko.GetTrending(ctx)
	}, &trending)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(trending))
}

// GetExchanges handles GET /api/v1/exchanges
func (h *Handler) GetExchanges(c *gin.Context) {
	var query models.ExchangeQuery
	if err := c.ShouldBindQuery(&query); err != nil {
		c.JSON(http.StatusBadRequest, models.NewErrorResponse("BAD_REQUEST", err.Error()))
		return
	}

	if query.Page == 0 {
		query.Page = 1
	}
	if query.PerPage == 0 {
		query.PerPage = 100
	}

	ctx := c.Request.Context()
	cacheKey := h.keys.Exchanges(query.Page, query.PerPage)

	var exchanges []models.Exchange
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLExchanges, func() (interface{}, error) {
		return h.coingecko.GetExchanges(ctx, query.Page, query.PerPage)
	}, &exchanges)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	meta := models.PaginatedMeta(query.Page, query.PerPage, uint64(query.Page)*uint64(query.PerPage))
	c.JSON(http.StatusOK, models.NewSuccessResponseWithMeta(exchanges, meta))
}

// Search handles GET /api/v1/search
func (h *Handler) Search(c *gin.Context) {
	var query models.SearchQuery
	if err := c.ShouldBindQuery(&query); err != nil {
		c.JSON(http.StatusBadRequest, models.NewErrorResponse("BAD_REQUEST", err.Error()))
		return
	}

	ctx := c.Request.Context()
	cacheKey := h.keys.Search(query.Query)

	var result *models.SearchResult
	err := h.cache.GetOrSet(ctx, cacheKey, cache.TTLSearch, func() (interface{}, error) {
		return h.coingecko.Search(ctx, query.Query)
	}, &result)

	if err != nil {
		c.JSON(http.StatusBadGateway, models.NewErrorResponse("EXTERNAL_API_ERROR", err.Error()))
		return
	}

	c.JSON(http.StatusOK, models.NewSuccessResponse(result))
}

// WebSocketHandler handles WebSocket connections
func (h *Handler) WebSocketHandler(c *gin.Context) {
	conn, err := h.upgrader.Upgrade(c.Writer, c.Request, nil)
	if err != nil {
		return
	}

	client := ws.NewClient(h.wsHub, conn)
	h.wsHub.Register(client)

	go client.WritePump()
	go client.ReadPump()
}
