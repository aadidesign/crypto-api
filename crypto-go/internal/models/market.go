package models

import (
	"time"
)

// MarketData represents market data snapshot
type MarketData struct {
	ID                        int64      `json:"id" db:"id"`
	CoinID                    string     `json:"coin_id" db:"coin_id"`
	PriceUSD                  *float64   `json:"price_usd,omitempty" db:"price_usd"`
	PriceBTC                  *float64   `json:"price_btc,omitempty" db:"price_btc"`
	MarketCapUSD              *float64   `json:"market_cap_usd,omitempty" db:"market_cap_usd"`
	MarketCapRank             *int       `json:"market_cap_rank,omitempty" db:"market_cap_rank"`
	FullyDilutedValuation     *float64   `json:"fully_diluted_valuation,omitempty" db:"fully_diluted_valuation"`
	TotalVolume24h            *float64   `json:"total_volume_24h,omitempty" db:"total_volume_24h"`
	High24h                   *float64   `json:"high_24h,omitempty" db:"high_24h"`
	Low24h                    *float64   `json:"low_24h,omitempty" db:"low_24h"`
	PriceChange24h            *float64   `json:"price_change_24h,omitempty" db:"price_change_24h"`
	PriceChangePercentage24h  *float64   `json:"price_change_percentage_24h,omitempty" db:"price_change_percentage_24h"`
	PriceChangePercentage7d   *float64   `json:"price_change_percentage_7d,omitempty" db:"price_change_percentage_7d"`
	PriceChangePercentage30d  *float64   `json:"price_change_percentage_30d,omitempty" db:"price_change_percentage_30d"`
	MarketCapChange24h        *float64   `json:"market_cap_change_24h,omitempty" db:"market_cap_change_24h"`
	CirculatingSupply         *float64   `json:"circulating_supply,omitempty" db:"circulating_supply"`
	TotalSupply               *float64   `json:"total_supply,omitempty" db:"total_supply"`
	MaxSupply                 *float64   `json:"max_supply,omitempty" db:"max_supply"`
	ATHUSD                    *float64   `json:"ath_usd,omitempty" db:"ath_usd"`
	ATHDate                   *time.Time `json:"ath_date,omitempty" db:"ath_date"`
	ATLUSD                    *float64   `json:"atl_usd,omitempty" db:"atl_usd"`
	ATLDate                   *time.Time `json:"atl_date,omitempty" db:"atl_date"`
	LastUpdated               *time.Time `json:"last_updated,omitempty" db:"last_updated"`
	RecordedAt                time.Time  `json:"recorded_at" db:"recorded_at"`
}

// MarketDataDetail represents detailed market data for API response
type MarketDataDetail struct {
	CurrentPrice                   PriceData  `json:"current_price"`
	MarketCap                      PriceData  `json:"market_cap"`
	MarketCapRank                  *int       `json:"market_cap_rank,omitempty"`
	FullyDilutedValuation          PriceData  `json:"fully_diluted_valuation"`
	TotalVolume                    PriceData  `json:"total_volume"`
	High24h                        PriceData  `json:"high_24h"`
	Low24h                         PriceData  `json:"low_24h"`
	PriceChange24h                 *float64   `json:"price_change_24h,omitempty"`
	PriceChangePercentage24h       *float64   `json:"price_change_percentage_24h,omitempty"`
	PriceChangePercentage7d        *float64   `json:"price_change_percentage_7d,omitempty"`
	PriceChangePercentage14d       *float64   `json:"price_change_percentage_14d,omitempty"`
	PriceChangePercentage30d       *float64   `json:"price_change_percentage_30d,omitempty"`
	PriceChangePercentage60d       *float64   `json:"price_change_percentage_60d,omitempty"`
	PriceChangePercentage200d      *float64   `json:"price_change_percentage_200d,omitempty"`
	PriceChangePercentage1y        *float64   `json:"price_change_percentage_1y,omitempty"`
	MarketCapChange24h             *float64   `json:"market_cap_change_24h,omitempty"`
	MarketCapChangePercentage24h   *float64   `json:"market_cap_change_percentage_24h,omitempty"`
	CirculatingSupply              *float64   `json:"circulating_supply,omitempty"`
	TotalSupply                    *float64   `json:"total_supply,omitempty"`
	MaxSupply                      *float64   `json:"max_supply,omitempty"`
	ATH                            PriceData  `json:"ath"`
	ATHChangePercentage            PriceData  `json:"ath_change_percentage"`
	ATHDate                        DateData   `json:"ath_date"`
	ATL                            PriceData  `json:"atl"`
	ATLChangePercentage            PriceData  `json:"atl_change_percentage"`
	ATLDate                        DateData   `json:"atl_date"`
	LastUpdated                    time.Time  `json:"last_updated"`
}

// PriceData holds prices in different currencies
type PriceData struct {
	USD *float64 `json:"usd,omitempty"`
	EUR *float64 `json:"eur,omitempty"`
	GBP *float64 `json:"gbp,omitempty"`
	BTC *float64 `json:"btc,omitempty"`
	ETH *float64 `json:"eth,omitempty"`
}

// DateData holds dates for different currencies
type DateData struct {
	USD *string `json:"usd,omitempty"`
	EUR *string `json:"eur,omitempty"`
	GBP *string `json:"gbp,omitempty"`
	BTC *string `json:"btc,omitempty"`
	ETH *string `json:"eth,omitempty"`
}

// PriceHistory represents a price history entry
type PriceHistory struct {
	ID           int64      `json:"id" db:"id"`
	CoinID       string     `json:"coin_id" db:"coin_id"`
	Timestamp    time.Time  `json:"timestamp" db:"timestamp"`
	PriceUSD     *float64   `json:"price_usd,omitempty" db:"price_usd"`
	MarketCapUSD *float64   `json:"market_cap_usd,omitempty" db:"market_cap_usd"`
	TotalVolume  *float64   `json:"total_volume,omitempty" db:"total_volume"`
}

// PricePoint represents a point in price history for charts
type PricePoint struct {
	Timestamp int64    `json:"timestamp"`
	Price     float64  `json:"price"`
	MarketCap *float64 `json:"market_cap,omitempty"`
	Volume    *float64 `json:"volume,omitempty"`
}

// OHLCData represents OHLC candlestick data
type OHLCData struct {
	ID          int64      `json:"id" db:"id"`
	CoinID      string     `json:"coin_id" db:"coin_id"`
	Timestamp   time.Time  `json:"timestamp" db:"timestamp"`
	Open        *float64   `json:"open,omitempty" db:"open"`
	High        *float64   `json:"high,omitempty" db:"high"`
	Low         *float64   `json:"low,omitempty" db:"low"`
	Close       *float64   `json:"close,omitempty" db:"close"`
	Granularity string     `json:"granularity" db:"granularity"`
}

// OHLCPoint represents OHLC data for API response
type OHLCPoint struct {
	Timestamp int64   `json:"timestamp"`
	Open      float64 `json:"open"`
	High      float64 `json:"high"`
	Low       float64 `json:"low"`
	Close     float64 `json:"close"`
}

// GlobalData represents global market statistics
type GlobalData struct {
	TotalMarketCap               map[string]float64 `json:"total_market_cap"`
	TotalVolume                  map[string]float64 `json:"total_volume"`
	MarketCapPercentage          map[string]float64 `json:"market_cap_percentage"`
	MarketCapChangePercentage24h float64            `json:"market_cap_change_percentage_24h_usd"`
	ActiveCryptocurrencies       int64              `json:"active_cryptocurrencies"`
	UpcomingICOs                 int64              `json:"upcoming_icos"`
	OngoingICOs                  int64              `json:"ongoing_icos"`
	EndedICOs                    int64              `json:"ended_icos"`
	Markets                      int64              `json:"markets"`
	UpdatedAt                    int64              `json:"updated_at"`
}

// Exchange represents an exchange
type Exchange struct {
	ID                        string   `json:"id"`
	Name                      string   `json:"name"`
	YearEstablished           *int     `json:"year_established,omitempty"`
	Country                   *string  `json:"country,omitempty"`
	Description               *string  `json:"description,omitempty"`
	URL                       *string  `json:"url,omitempty"`
	Image                     *string  `json:"image,omitempty"`
	HasTradingIncentive       *bool    `json:"has_trading_incentive,omitempty"`
	TrustScore                *int     `json:"trust_score,omitempty"`
	TrustScoreRank            *int     `json:"trust_score_rank,omitempty"`
	TradeVolume24hBTC         *float64 `json:"trade_volume_24h_btc,omitempty"`
	TradeVolume24hBTCNormalized *float64 `json:"trade_volume_24h_btc_normalized,omitempty"`
}

// SimplePrice represents simple price data
type SimplePrice struct {
	USD            *float64 `json:"usd,omitempty"`
	USDMarketCap   *float64 `json:"usd_market_cap,omitempty"`
	USD24hVol      *float64 `json:"usd_24h_vol,omitempty"`
	USD24hChange   *float64 `json:"usd_24h_change,omitempty"`
	LastUpdatedAt  *int64   `json:"last_updated_at,omitempty"`
}
