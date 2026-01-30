package main

import (
	"context"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/rs/zerolog"
	"github.com/rs/zerolog/log"
	"github.com/yourusername/crypto-api/internal/api"
	"github.com/yourusername/crypto-api/internal/cache"
	"github.com/yourusername/crypto-api/internal/config"
	"github.com/yourusername/crypto-api/internal/external"
	"github.com/yourusername/crypto-api/internal/websocket"
)

func main() {
	// Load configuration
	cfg, err := config.Load()
	if err != nil {
		log.Fatal().Err(err).Msg("Failed to load configuration")
	}

	// Initialize logging
	initLogging(cfg.Logging)

	log.Info().Msg("Starting Crypto API server (Go)")
	log.Info().Str("version", "1.0.0").Msg("Server version")

	// Initialize Redis cache
	log.Info().Msg("Connecting to Redis...")
	cacheClient, err := cache.NewClient(&cfg.Redis)
	if err != nil {
		log.Fatal().Err(err).Msg("Failed to connect to Redis")
	}
	defer cacheClient.Close()

	// Initialize CoinGecko client
	log.Info().Msg("Initializing CoinGecko client...")
	cgClient := external.NewCoinGeckoClient(&cfg.CoinGecko)

	// Initialize WebSocket hub
	wsHub := websocket.NewHub()
	go wsHub.Run()

	// Create dependencies
	deps := &api.Dependencies{
		Config:    cfg,
		Cache:     cacheClient,
		CoinGecko: cgClient,
		WSHub:     wsHub,
	}

	// Create router
	router := api.NewRouter(deps)

	// Create server
	server := &http.Server{
		Addr:         cfg.Server.Address(),
		Handler:      router,
		ReadTimeout:  30 * time.Second,
		WriteTimeout: 30 * time.Second,
		IdleTimeout:  60 * time.Second,
	}

	// Start server in goroutine
	go func() {
		log.Info().Str("address", cfg.Server.Address()).Msg("Server listening")
		log.Info().Msgf("API documentation: http://%s/api/v1/health", cfg.Server.Address())
		log.Info().Msgf("WebSocket endpoint: ws://%s/ws/prices", cfg.Server.Address())

		if err := server.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			log.Fatal().Err(err).Msg("Server failed")
		}
	}()

	// Wait for interrupt signal
	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	log.Info().Msg("Shutting down server...")

	// Graceful shutdown
	ctx, cancel := context.WithTimeout(context.Background(), cfg.Server.GracefulShutdownTimeout)
	defer cancel()

	if err := server.Shutdown(ctx); err != nil {
		log.Error().Err(err).Msg("Server forced to shutdown")
	}

	log.Info().Msg("Server exited gracefully")
}

func initLogging(cfg config.LoggingConfig) {
	// Set log level
	level, err := zerolog.ParseLevel(cfg.Level)
	if err != nil {
		level = zerolog.InfoLevel
	}
	zerolog.SetGlobalLevel(level)

	// Set output format
	if cfg.Format == "pretty" {
		log.Logger = log.Output(zerolog.ConsoleWriter{Out: os.Stderr, TimeFormat: time.RFC3339})
	} else {
		zerolog.TimeFieldFormat = time.RFC3339
	}
}
