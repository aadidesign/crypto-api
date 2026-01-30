package cache

import (
	"context"
	"encoding/json"
	"fmt"
	"time"

	"github.com/redis/go-redis/v9"
	"github.com/rs/zerolog/log"
	"github.com/yourusername/crypto-api/internal/config"
)

// Client wraps Redis client with caching operations
type Client struct {
	client     *redis.Client
	defaultTTL time.Duration
}

// NewClient creates a new cache client
func NewClient(cfg *config.RedisConfig) (*Client, error) {
	opt, err := redis.ParseURL(cfg.URL)
	if err != nil {
		return nil, fmt.Errorf("failed to parse Redis URL: %w", err)
	}

	opt.PoolSize = cfg.PoolSize

	client := redis.NewClient(opt)

	// Test connection
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()

	if err := client.Ping(ctx).Err(); err != nil {
		return nil, fmt.Errorf("failed to connect to Redis: %w", err)
	}

	log.Info().Str("url", cfg.URL).Msg("Connected to Redis")

	return &Client{
		client:     client,
		defaultTTL: cfg.DefaultTTL,
	}, nil
}

// Get retrieves a value from cache
func (c *Client) Get(ctx context.Context, key string, dest interface{}) error {
	data, err := c.client.Get(ctx, key).Bytes()
	if err != nil {
		if err == redis.Nil {
			return ErrCacheMiss
		}
		return err
	}

	log.Debug().Str("key", key).Msg("Cache hit")

	return json.Unmarshal(data, dest)
}

// Set stores a value in cache with default TTL
func (c *Client) Set(ctx context.Context, key string, value interface{}) error {
	return c.SetWithTTL(ctx, key, value, c.defaultTTL)
}

// SetWithTTL stores a value in cache with custom TTL
func (c *Client) SetWithTTL(ctx context.Context, key string, value interface{}, ttl time.Duration) error {
	data, err := json.Marshal(value)
	if err != nil {
		return err
	}

	log.Debug().Str("key", key).Dur("ttl", ttl).Msg("Caching value")

	return c.client.Set(ctx, key, data, ttl).Err()
}

// Delete removes a key from cache
func (c *Client) Delete(ctx context.Context, key string) error {
	return c.client.Del(ctx, key).Err()
}

// DeletePattern removes keys matching a pattern
func (c *Client) DeletePattern(ctx context.Context, pattern string) (int64, error) {
	var cursor uint64
	var deleted int64

	for {
		keys, nextCursor, err := c.client.Scan(ctx, cursor, pattern, 100).Result()
		if err != nil {
			return deleted, err
		}

		if len(keys) > 0 {
			n, err := c.client.Del(ctx, keys...).Result()
			if err != nil {
				return deleted, err
			}
			deleted += n
		}

		cursor = nextCursor
		if cursor == 0 {
			break
		}
	}

	return deleted, nil
}

// Exists checks if a key exists
func (c *Client) Exists(ctx context.Context, key string) (bool, error) {
	n, err := c.client.Exists(ctx, key).Result()
	return n > 0, err
}

// GetOrSet implements cache-aside pattern
func (c *Client) GetOrSet(ctx context.Context, key string, ttl time.Duration, fetchFn func() (interface{}, error), dest interface{}) error {
	// Try cache first
	err := c.Get(ctx, key, dest)
	if err == nil {
		return nil
	}
	if err != ErrCacheMiss {
		log.Warn().Err(err).Str("key", key).Msg("Cache get error")
	}

	// Fetch fresh data
	value, err := fetchFn()
	if err != nil {
		return err
	}

	// Marshal and store
	data, err := json.Marshal(value)
	if err != nil {
		return err
	}

	// Unmarshal into destination
	if err := json.Unmarshal(data, dest); err != nil {
		return err
	}

	// Store in cache (don't fail request if cache fails)
	if err := c.SetWithTTL(ctx, key, value, ttl); err != nil {
		log.Warn().Err(err).Str("key", key).Msg("Failed to cache value")
	}

	return nil
}

// Ping checks Redis connectivity
func (c *Client) Ping(ctx context.Context) (uint64, error) {
	start := time.Now()
	if err := c.client.Ping(ctx).Err(); err != nil {
		return 0, err
	}
	return uint64(time.Since(start).Milliseconds()), nil
}

// Close closes the Redis connection
func (c *Client) Close() error {
	return c.client.Close()
}

// ErrCacheMiss is returned when key is not found in cache
var ErrCacheMiss = fmt.Errorf("cache miss")

// Cache key builders
type Keys struct{}

// CoinDetail returns cache key for coin detail
func (Keys) CoinDetail(id string) string {
	return fmt.Sprintf("coin:%s", id)
}

// CoinMarket returns cache key for coin market data
func (Keys) CoinMarket(id string) string {
	return fmt.Sprintf("market:%s", id)
}

// CoinsList returns cache key for coins list
func (Keys) CoinsList(page, perPage uint32, order string) string {
	return fmt.Sprintf("coins:list:%d:%d:%s", page, perPage, order)
}

// PriceHistory returns cache key for price history
func (Keys) PriceHistory(id string, days uint32) string {
	return fmt.Sprintf("history:%s:%d", id, days)
}

// OHLC returns cache key for OHLC data
func (Keys) OHLC(id string, days uint32) string {
	return fmt.Sprintf("ohlc:%s:%d", id, days)
}

// SimplePrices returns cache key for simple prices
func (Keys) SimplePrices(ids string) string {
	return fmt.Sprintf("prices:%s", ids)
}

// Trending returns cache key for trending
func (Keys) Trending() string {
	return "trending"
}

// Global returns cache key for global data
func (Keys) Global() string {
	return "global"
}

// Search returns cache key for search
func (Keys) Search(query string) string {
	return fmt.Sprintf("search:%s", query)
}

// Exchanges returns cache key for exchanges
func (Keys) Exchanges(page, perPage uint32) string {
	return fmt.Sprintf("exchanges:%d:%d", page, perPage)
}

// Cache TTL constants
const (
	TTLCoinDetail  = 5 * time.Minute
	TTLMarketData  = 30 * time.Second
	TTLCoinsList   = 1 * time.Minute
	TTLPriceHistory = 5 * time.Minute
	TTLOHLC        = 5 * time.Minute
	TTLSimplePrices = 30 * time.Second
	TTLTrending    = 5 * time.Minute
	TTLGlobal      = 1 * time.Minute
	TTLSearch      = 5 * time.Minute
	TTLExchanges   = 5 * time.Minute
)
