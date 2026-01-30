package api

import (
	"context"
	"net/http"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/yourusername/crypto-api/internal/api/handlers"
	"github.com/yourusername/crypto-api/internal/api/middleware"
	"github.com/yourusername/crypto-api/internal/cache"
	"github.com/yourusername/crypto-api/internal/config"
	"github.com/yourusername/crypto-api/internal/external"
	"github.com/yourusername/crypto-api/internal/websocket"
)

// Dependencies holds all service dependencies
type Dependencies struct {
	Config    *config.Config
	Cache     *cache.Client
	CoinGecko *external.CoinGeckoClient
	WSHub     *websocket.Hub
}

// NewRouter creates and configures the Gin router
func NewRouter(deps *Dependencies) *gin.Engine {
	// Set Gin mode based on environment
	gin.SetMode(gin.ReleaseMode)

	router := gin.New()

	// Global middleware
	router.Use(gin.Recovery())
	router.Use(middleware.RequestID())
	router.Use(middleware.Logger())
	router.Use(middleware.CORS())
	router.Use(middleware.SecurityHeaders())

	// Rate limiting
	rateLimiter := middleware.NewRateLimiter(
		deps.Config.RateLimit.RequestsPerSecond,
		deps.Config.RateLimit.BurstSize,
	)
	router.Use(rateLimiter.Middleware())

	// Request timeout
	router.Use(middleware.Timeout(deps.Config.Server.RequestTimeout))

	// Create handler with dependencies
	h := handlers.NewHandler(deps.Cache, deps.CoinGecko, deps.WSHub)

	// API v1 routes
	v1 := router.Group("/api/v1")
	{
		// Health endpoints
		v1.GET("/health", h.HealthCheck)
		v1.GET("/ping", h.Ping)

		// Coin endpoints
		v1.GET("/coins", h.ListCoins)
		v1.GET("/coins/:id", h.GetCoin)
		v1.GET("/coins/:id/market", h.GetCoinMarket)
		v1.GET("/coins/:id/history", h.GetPriceHistory)
		v1.GET("/coins/:id/ohlc", h.GetOHLC)

		// Price endpoints
		v1.GET("/prices", h.GetSimplePrices)

		// Market endpoints
		v1.GET("/global", h.GetGlobal)
		v1.GET("/trending", h.GetTrending)
		v1.GET("/exchanges", h.GetExchanges)

		// Search endpoint
		v1.GET("/search", h.Search)
	}

	// WebSocket routes
	ws := router.Group("/ws")
	{
		ws.GET("/prices", h.WebSocketHandler)
	}

	return router
}

// Server represents the HTTP server
type Server struct {
	router *gin.Engine
	server *http.Server
	config *config.ServerConfig
}

// NewServer creates a new HTTP server
func NewServer(router *gin.Engine, cfg *config.ServerConfig) *Server {
	return &Server{
		router: router,
		config: cfg,
		server: &http.Server{
			Addr:         cfg.Address(),
			Handler:      router,
			ReadTimeout:  30 * time.Second,
			WriteTimeout: 30 * time.Second,
			IdleTimeout:  60 * time.Second,
		},
	}
}

// Start starts the HTTP server
func (s *Server) Start() error {
	return s.server.ListenAndServe()
}

// Shutdown gracefully shuts down the server
func (s *Server) Shutdown(timeout time.Duration) error {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	return s.server.Shutdown(ctx)
}
