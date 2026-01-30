package models

import (
	"time"
)

// Coin represents a cryptocurrency with full metadata
type Coin struct {
	ID               string            `json:"id" db:"id"`
	Symbol           string            `json:"symbol" db:"symbol"`
	Name             string            `json:"name" db:"name"`
	ImageURL         *string           `json:"image_url,omitempty" db:"image_url"`
	Description      *string           `json:"description,omitempty" db:"description"`
	HomepageURL      *string           `json:"homepage_url,omitempty" db:"homepage_url"`
	GithubURL        *string           `json:"github_url,omitempty" db:"github_url"`
	TwitterHandle    *string           `json:"twitter_handle,omitempty" db:"twitter_handle"`
	RedditURL        *string           `json:"reddit_url,omitempty" db:"reddit_url"`
	GenesisDate      *time.Time        `json:"genesis_date,omitempty" db:"genesis_date"`
	HashingAlgorithm *string           `json:"hashing_algorithm,omitempty" db:"hashing_algorithm"`
	Categories       []string          `json:"categories,omitempty" db:"categories"`
	Platforms        map[string]string `json:"platforms,omitempty" db:"platforms"`
	CreatedAt        time.Time         `json:"created_at" db:"created_at"`
	UpdatedAt        time.Time         `json:"updated_at" db:"updated_at"`
}

// CoinSummary represents a simplified coin for list responses
type CoinSummary struct {
	ID                       string   `json:"id"`
	Symbol                   string   `json:"symbol"`
	Name                     string   `json:"name"`
	Image                    *string  `json:"image,omitempty"`
	CurrentPrice             *float64 `json:"current_price,omitempty"`
	MarketCap                *float64 `json:"market_cap,omitempty"`
	MarketCapRank            *int     `json:"market_cap_rank,omitempty"`
	PriceChangePercentage24h *float64 `json:"price_change_percentage_24h,omitempty"`
	TotalVolume              *float64 `json:"total_volume,omitempty"`
}

// CoinDetail represents detailed coin information
type CoinDetail struct {
	ID               string            `json:"id"`
	Symbol           string            `json:"symbol"`
	Name             string            `json:"name"`
	Image            CoinImage         `json:"image"`
	Description      *string           `json:"description,omitempty"`
	Links            CoinLinks         `json:"links"`
	GenesisDate      *string           `json:"genesis_date,omitempty"`
	HashingAlgorithm *string           `json:"hashing_algorithm,omitempty"`
	Categories       []string          `json:"categories"`
	Platforms        map[string]string `json:"platforms"`
	MarketData       *MarketDataDetail `json:"market_data,omitempty"`
	LastUpdated      time.Time         `json:"last_updated"`
}

// CoinImage holds image URLs for different sizes
type CoinImage struct {
	Thumb *string `json:"thumb,omitempty"`
	Small *string `json:"small,omitempty"`
	Large *string `json:"large,omitempty"`
}

// CoinLinks holds various links related to a coin
type CoinLinks struct {
	Homepage                  []string `json:"homepage"`
	BlockchainSite            []string `json:"blockchain_site"`
	OfficialForumURL          []string `json:"official_forum_url"`
	ChatURL                   []string `json:"chat_url"`
	AnnouncementURL           []string `json:"announcement_url"`
	TwitterScreenName         *string  `json:"twitter_screen_name,omitempty"`
	FacebookUsername          *string  `json:"facebook_username,omitempty"`
	TelegramChannelIdentifier *string  `json:"telegram_channel_identifier,omitempty"`
	SubredditURL              *string  `json:"subreddit_url,omitempty"`
	ReposURL                  ReposURL `json:"repos_url"`
}

// ReposURL holds repository URLs
type ReposURL struct {
	Github    []string `json:"github"`
	Bitbucket []string `json:"bitbucket"`
}

// TrendingCoin represents a trending cryptocurrency
type TrendingCoin struct {
	ID            string  `json:"id"`
	CoinID        int64   `json:"coin_id"`
	Name          string  `json:"name"`
	Symbol        string  `json:"symbol"`
	MarketCapRank *int    `json:"market_cap_rank,omitempty"`
	Thumb         string  `json:"thumb"`
	Small         string  `json:"small"`
	Large         string  `json:"large"`
	Slug          string  `json:"slug"`
	PriceBTC      float64 `json:"price_btc"`
	Score         int     `json:"score"`
}

// SearchResult holds search results
type SearchResult struct {
	Coins      []SearchCoin     `json:"coins"`
	Exchanges  []SearchExchange `json:"exchanges"`
	Categories []SearchCategory `json:"categories"`
	NFTs       []SearchNFT      `json:"nfts"`
}

// SearchCoin represents a coin in search results
type SearchCoin struct {
	ID            string `json:"id"`
	Name          string `json:"name"`
	APISymbol     string `json:"api_symbol"`
	Symbol        string `json:"symbol"`
	MarketCapRank *int   `json:"market_cap_rank,omitempty"`
	Thumb         string `json:"thumb"`
	Large         string `json:"large"`
}

// SearchExchange represents an exchange in search results
type SearchExchange struct {
	ID         string `json:"id"`
	Name       string `json:"name"`
	MarketType string `json:"market_type"`
	Thumb      string `json:"thumb"`
	Large      string `json:"large"`
}

// SearchCategory represents a category in search results
type SearchCategory struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

// SearchNFT represents an NFT in search results
type SearchNFT struct {
	ID     string `json:"id"`
	Name   string `json:"name"`
	Symbol string `json:"symbol"`
	Thumb  string `json:"thumb"`
}
