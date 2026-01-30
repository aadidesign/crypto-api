package external

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"sync"
	"time"

	"github.com/rs/zerolog/log"
	"github.com/yourusername/crypto-api/internal/config"
	"github.com/yourusername/crypto-api/internal/models"
	"golang.org/x/time/rate"
)

// CoinGeckoClient is a client for the CoinGecko API
type CoinGeckoClient struct {
	client      *http.Client
	baseURL     string
	apiKey      string
	rateLimiter *rate.Limiter
	mu          sync.RWMutex
}

// NewCoinGeckoClient creates a new CoinGecko API client
func NewCoinGeckoClient(cfg *config.CoinGeckoConfig) *CoinGeckoClient {
	// Create rate limiter: requests per minute / 60 = requests per second
	rps := float64(cfg.RateLimitPerMin) / 60.0
	limiter := rate.NewLimiter(rate.Limit(rps), cfg.RateLimitPerMin)

	return &CoinGeckoClient{
		client: &http.Client{
			Timeout: cfg.Timeout,
		},
		baseURL:     cfg.BaseURL,
		apiKey:      cfg.APIKey,
		rateLimiter: limiter,
	}
}

func (c *CoinGeckoClient) doRequest(ctx context.Context, endpoint string, result interface{}) error {
	// Wait for rate limiter
	if err := c.rateLimiter.Wait(ctx); err != nil {
		return fmt.Errorf("rate limit error: %w", err)
	}

	reqURL := c.baseURL + endpoint
	if c.apiKey != "" {
		if len(reqURL) > 0 && reqURL[len(reqURL)-1] != '?' {
			if url.QueryEscape(endpoint) == endpoint {
				reqURL += "&x_cg_demo_api_key=" + c.apiKey
			} else {
				reqURL += "?x_cg_demo_api_key=" + c.apiKey
			}
		}
	}

	req, err := http.NewRequestWithContext(ctx, http.MethodGet, reqURL, nil)
	if err != nil {
		return fmt.Errorf("failed to create request: %w", err)
	}

	req.Header.Set("Accept", "application/json")

	log.Debug().Str("endpoint", endpoint).Msg("Fetching from CoinGecko")

	resp, err := c.client.Do(req)
	if err != nil {
		return fmt.Errorf("request failed: %w", err)
	}
	defer resp.Body.Close()

	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return fmt.Errorf("failed to read response: %w", err)
	}

	switch resp.StatusCode {
	case http.StatusOK:
		if err := json.Unmarshal(body, result); err != nil {
			return fmt.Errorf("failed to unmarshal response: %w", err)
		}
		return nil
	case http.StatusTooManyRequests:
		return fmt.Errorf("rate limit exceeded")
	case http.StatusNotFound:
		return fmt.Errorf("resource not found")
	default:
		return fmt.Errorf("API error: %d - %s", resp.StatusCode, string(body))
	}
}

// GetCoinsMarkets fetches coins with market data
func (c *CoinGeckoClient) GetCoinsMarkets(ctx context.Context, vsCurrency string, page, perPage uint32, order string, sparkline bool, priceChangePercentage string) ([]models.CoinSummary, error) {
	endpoint := fmt.Sprintf("/coins/markets?vs_currency=%s&order=%s&per_page=%d&page=%d&sparkline=%t",
		vsCurrency, order, perPage, page, sparkline)

	if priceChangePercentage != "" {
		endpoint += "&price_change_percentage=" + priceChangePercentage
	}

	var result []coinGeckoListItem
	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	coins := make([]models.CoinSummary, len(result))
	for i, item := range result {
		coins[i] = models.CoinSummary{
			ID:                       item.ID,
			Symbol:                   item.Symbol,
			Name:                     item.Name,
			Image:                    item.Image,
			CurrentPrice:             item.CurrentPrice,
			MarketCap:                item.MarketCap,
			MarketCapRank:            item.MarketCapRank,
			PriceChangePercentage24h: item.PriceChangePercentage24h,
			TotalVolume:              item.TotalVolume,
		}
	}

	return coins, nil
}

// GetCoinDetail fetches detailed coin information
func (c *CoinGeckoClient) GetCoinDetail(ctx context.Context, id string) (*models.CoinDetail, error) {
	endpoint := fmt.Sprintf("/coins/%s?localization=false&tickers=false&market_data=true&community_data=false&developer_data=false&sparkline=false", id)

	var result coinGeckoDetail
	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	return transformCoinDetail(&result), nil
}

// GetCoinMarketChart fetches historical price data
func (c *CoinGeckoClient) GetCoinMarketChart(ctx context.Context, id, vsCurrency string, days uint32, interval string) ([]models.PricePoint, error) {
	endpoint := fmt.Sprintf("/coins/%s/market_chart?vs_currency=%s&days=%d", id, vsCurrency, days)
	if interval != "" {
		endpoint += "&interval=" + interval
	}

	var result struct {
		Prices       [][]float64 `json:"prices"`
		MarketCaps   [][]float64 `json:"market_caps"`
		TotalVolumes [][]float64 `json:"total_volumes"`
	}
	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	points := make([]models.PricePoint, len(result.Prices))
	for i, p := range result.Prices {
		var marketCap, volume *float64
		if i < len(result.MarketCaps) && len(result.MarketCaps[i]) > 1 {
			mc := result.MarketCaps[i][1]
			marketCap = &mc
		}
		if i < len(result.TotalVolumes) && len(result.TotalVolumes[i]) > 1 {
			v := result.TotalVolumes[i][1]
			volume = &v
		}

		points[i] = models.PricePoint{
			Timestamp: int64(p[0]),
			Price:     p[1],
			MarketCap: marketCap,
			Volume:    volume,
		}
	}

	return points, nil
}

// GetCoinOHLC fetches OHLC candlestick data
func (c *CoinGeckoClient) GetCoinOHLC(ctx context.Context, id, vsCurrency string, days uint32) ([]models.OHLCPoint, error) {
	endpoint := fmt.Sprintf("/coins/%s/ohlc?vs_currency=%s&days=%d", id, vsCurrency, days)

	var result [][]float64
	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	ohlc := make([]models.OHLCPoint, 0, len(result))
	for _, candle := range result {
		if len(candle) >= 5 {
			ohlc = append(ohlc, models.OHLCPoint{
				Timestamp: int64(candle[0]),
				Open:      candle[1],
				High:      candle[2],
				Low:       candle[3],
				Close:     candle[4],
			})
		}
	}

	return ohlc, nil
}

// GetSimplePrice fetches simple prices for multiple coins
func (c *CoinGeckoClient) GetSimplePrice(ctx context.Context, ids, vsCurrencies string, includeMarketCap, include24hrVol, include24hrChange, includeLastUpdated bool) (map[string]models.SimplePrice, error) {
	endpoint := fmt.Sprintf("/simple/price?ids=%s&vs_currencies=%s&include_market_cap=%t&include_24hr_vol=%t&include_24hr_change=%t&include_last_updated_at=%t",
		ids, vsCurrencies, includeMarketCap, include24hrVol, include24hrChange, includeLastUpdated)

	var result map[string]map[string]float64
	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	prices := make(map[string]models.SimplePrice)
	for coinID, data := range result {
		sp := models.SimplePrice{}
		if v, ok := data["usd"]; ok {
			sp.USD = &v
		}
		if v, ok := data["usd_market_cap"]; ok {
			sp.USDMarketCap = &v
		}
		if v, ok := data["usd_24h_vol"]; ok {
			sp.USD24hVol = &v
		}
		if v, ok := data["usd_24h_change"]; ok {
			sp.USD24hChange = &v
		}
		if v, ok := data["last_updated_at"]; ok {
			ts := int64(v)
			sp.LastUpdatedAt = &ts
		}
		prices[coinID] = sp
	}

	return prices, nil
}

// GetGlobal fetches global market statistics
func (c *CoinGeckoClient) GetGlobal(ctx context.Context) (*models.GlobalData, error) {
	var result struct {
		Data struct {
			ActiveCryptocurrencies       int64              `json:"active_cryptocurrencies"`
			UpcomingICOs                 int64              `json:"upcoming_icos"`
			OngoingICOs                  int64              `json:"ongoing_icos"`
			EndedICOs                    int64              `json:"ended_icos"`
			Markets                      int64              `json:"markets"`
			TotalMarketCap               map[string]float64 `json:"total_market_cap"`
			TotalVolume                  map[string]float64 `json:"total_volume"`
			MarketCapPercentage          map[string]float64 `json:"market_cap_percentage"`
			MarketCapChangePercentage24h float64            `json:"market_cap_change_percentage_24h_usd"`
			UpdatedAt                    int64              `json:"updated_at"`
		} `json:"data"`
	}

	if err := c.doRequest(ctx, "/global", &result); err != nil {
		return nil, err
	}

	return &models.GlobalData{
		ActiveCryptocurrencies:       result.Data.ActiveCryptocurrencies,
		UpcomingICOs:                 result.Data.UpcomingICOs,
		OngoingICOs:                  result.Data.OngoingICOs,
		EndedICOs:                    result.Data.EndedICOs,
		Markets:                      result.Data.Markets,
		TotalMarketCap:               result.Data.TotalMarketCap,
		TotalVolume:                  result.Data.TotalVolume,
		MarketCapPercentage:          result.Data.MarketCapPercentage,
		MarketCapChangePercentage24h: result.Data.MarketCapChangePercentage24h,
		UpdatedAt:                    result.Data.UpdatedAt,
	}, nil
}

// GetTrending fetches trending coins
func (c *CoinGeckoClient) GetTrending(ctx context.Context) ([]models.TrendingCoin, error) {
	var result struct {
		Coins []struct {
			Item struct {
				ID            string  `json:"id"`
				CoinID        int64   `json:"coin_id"`
				Name          string  `json:"name"`
				Symbol        string  `json:"symbol"`
				MarketCapRank *int    `json:"market_cap_rank"`
				Thumb         string  `json:"thumb"`
				Small         string  `json:"small"`
				Large         string  `json:"large"`
				Slug          string  `json:"slug"`
				PriceBTC      float64 `json:"price_btc"`
				Score         int     `json:"score"`
			} `json:"item"`
		} `json:"coins"`
	}

	if err := c.doRequest(ctx, "/search/trending", &result); err != nil {
		return nil, err
	}

	coins := make([]models.TrendingCoin, len(result.Coins))
	for i, c := range result.Coins {
		coins[i] = models.TrendingCoin{
			ID:            c.Item.ID,
			CoinID:        c.Item.CoinID,
			Name:          c.Item.Name,
			Symbol:        c.Item.Symbol,
			MarketCapRank: c.Item.MarketCapRank,
			Thumb:         c.Item.Thumb,
			Small:         c.Item.Small,
			Large:         c.Item.Large,
			Slug:          c.Item.Slug,
			PriceBTC:      c.Item.PriceBTC,
			Score:         c.Item.Score,
		}
	}

	return coins, nil
}

// Search searches for coins, exchanges, and categories
func (c *CoinGeckoClient) Search(ctx context.Context, query string) (*models.SearchResult, error) {
	endpoint := "/search?query=" + url.QueryEscape(query)

	var result struct {
		Coins      []models.SearchCoin     `json:"coins"`
		Exchanges  []models.SearchExchange `json:"exchanges"`
		Categories []models.SearchCategory `json:"categories"`
		NFTs       []models.SearchNFT      `json:"nfts"`
	}

	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	return &models.SearchResult{
		Coins:      result.Coins,
		Exchanges:  result.Exchanges,
		Categories: result.Categories,
		NFTs:       result.NFTs,
	}, nil
}

// GetExchanges fetches exchange list
func (c *CoinGeckoClient) GetExchanges(ctx context.Context, page, perPage uint32) ([]models.Exchange, error) {
	endpoint := fmt.Sprintf("/exchanges?per_page=%d&page=%d", perPage, page)

	var result []models.Exchange
	if err := c.doRequest(ctx, endpoint, &result); err != nil {
		return nil, err
	}

	return result, nil
}

// Ping checks API connectivity
func (c *CoinGeckoClient) Ping(ctx context.Context) (uint64, error) {
	start := time.Now()

	var result struct {
		GeckoSays string `json:"gecko_says"`
	}
	if err := c.doRequest(ctx, "/ping", &result); err != nil {
		return 0, err
	}

	return uint64(time.Since(start).Milliseconds()), nil
}

// Helper types for CoinGecko responses
type coinGeckoListItem struct {
	ID                       string   `json:"id"`
	Symbol                   string   `json:"symbol"`
	Name                     string   `json:"name"`
	Image                    *string  `json:"image"`
	CurrentPrice             *float64 `json:"current_price"`
	MarketCap                *float64 `json:"market_cap"`
	MarketCapRank            *int     `json:"market_cap_rank"`
	TotalVolume              *float64 `json:"total_volume"`
	PriceChangePercentage24h *float64 `json:"price_change_percentage_24h"`
}

type coinGeckoDetail struct {
	ID               string                 `json:"id"`
	Symbol           string                 `json:"symbol"`
	Name             string                 `json:"name"`
	Platforms        map[string]*string     `json:"platforms"`
	HashingAlgorithm *string                `json:"hashing_algorithm"`
	Categories       []string               `json:"categories"`
	Description      map[string]string      `json:"description"`
	Links            *coinGeckoLinks        `json:"links"`
	Image            *coinGeckoImage        `json:"image"`
	GenesisDate      *string                `json:"genesis_date"`
	MarketCapRank    *int                   `json:"market_cap_rank"`
	MarketData       *coinGeckoMarketData   `json:"market_data"`
	LastUpdated      *string                `json:"last_updated"`
}

type coinGeckoLinks struct {
	Homepage                  []string           `json:"homepage"`
	BlockchainSite            []string           `json:"blockchain_site"`
	OfficialForumURL          []string           `json:"official_forum_url"`
	ChatURL                   []string           `json:"chat_url"`
	AnnouncementURL           []string           `json:"announcement_url"`
	TwitterScreenName         *string            `json:"twitter_screen_name"`
	FacebookUsername          *string            `json:"facebook_username"`
	TelegramChannelIdentifier *string            `json:"telegram_channel_identifier"`
	SubredditURL              *string            `json:"subreddit_url"`
	ReposURL                  *coinGeckoReposURL `json:"repos_url"`
}

type coinGeckoReposURL struct {
	Github    []string `json:"github"`
	Bitbucket []string `json:"bitbucket"`
}

type coinGeckoImage struct {
	Thumb *string `json:"thumb"`
	Small *string `json:"small"`
	Large *string `json:"large"`
}

type coinGeckoMarketData struct {
	CurrentPrice                 map[string]float64  `json:"current_price"`
	MarketCap                    map[string]float64  `json:"market_cap"`
	MarketCapRank                *int                `json:"market_cap_rank"`
	TotalVolume                  map[string]float64  `json:"total_volume"`
	High24h                      map[string]float64  `json:"high_24h"`
	Low24h                       map[string]float64  `json:"low_24h"`
	PriceChange24h               *float64            `json:"price_change_24h"`
	PriceChangePercentage24h     *float64            `json:"price_change_percentage_24h"`
	PriceChangePercentage7d      *float64            `json:"price_change_percentage_7d"`
	PriceChangePercentage30d     *float64            `json:"price_change_percentage_30d"`
	CirculatingSupply            *float64            `json:"circulating_supply"`
	TotalSupply                  *float64            `json:"total_supply"`
	MaxSupply                    *float64            `json:"max_supply"`
	ATH                          map[string]float64  `json:"ath"`
	ATHDate                      map[string]string   `json:"ath_date"`
	ATL                          map[string]float64  `json:"atl"`
	ATLDate                      map[string]string   `json:"atl_date"`
	LastUpdated                  *string             `json:"last_updated"`
}

func transformCoinDetail(detail *coinGeckoDetail) *models.CoinDetail {
	result := &models.CoinDetail{
		ID:               detail.ID,
		Symbol:           detail.Symbol,
		Name:             detail.Name,
		GenesisDate:      detail.GenesisDate,
		HashingAlgorithm: detail.HashingAlgorithm,
		Categories:       detail.Categories,
		LastUpdated:      time.Now(),
	}

	if desc, ok := detail.Description["en"]; ok {
		result.Description = &desc
	}

	if detail.Image != nil {
		result.Image = models.CoinImage{
			Thumb: detail.Image.Thumb,
			Small: detail.Image.Small,
			Large: detail.Image.Large,
		}
	}

	if detail.Links != nil {
		result.Links = models.CoinLinks{
			Homepage:                  detail.Links.Homepage,
			BlockchainSite:            detail.Links.BlockchainSite,
			OfficialForumURL:          detail.Links.OfficialForumURL,
			ChatURL:                   detail.Links.ChatURL,
			AnnouncementURL:           detail.Links.AnnouncementURL,
			TwitterScreenName:         detail.Links.TwitterScreenName,
			FacebookUsername:          detail.Links.FacebookUsername,
			TelegramChannelIdentifier: detail.Links.TelegramChannelIdentifier,
			SubredditURL:              detail.Links.SubredditURL,
		}
		if detail.Links.ReposURL != nil {
			result.Links.ReposURL = models.ReposURL{
				Github:    detail.Links.ReposURL.Github,
				Bitbucket: detail.Links.ReposURL.Bitbucket,
			}
		}
	}

	// Transform platforms
	result.Platforms = make(map[string]string)
	for k, v := range detail.Platforms {
		if v != nil {
			result.Platforms[k] = *v
		}
	}

	return result
}
