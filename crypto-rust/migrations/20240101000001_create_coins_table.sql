-- Create coins metadata table
CREATE TABLE IF NOT EXISTS coins (
    id VARCHAR(100) PRIMARY KEY,
    symbol VARCHAR(20) NOT NULL,
    name VARCHAR(200) NOT NULL,
    image_url TEXT,
    description TEXT,
    homepage_url TEXT,
    github_url TEXT,
    twitter_handle VARCHAR(100),
    reddit_url TEXT,
    genesis_date DATE,
    hashing_algorithm VARCHAR(50),
    categories JSONB,
    platforms JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_coins_symbol ON coins(symbol);
CREATE INDEX IF NOT EXISTS idx_coins_name ON coins(name);
CREATE INDEX IF NOT EXISTS idx_coins_updated_at ON coins(updated_at DESC);

-- Create market data snapshots table
CREATE TABLE IF NOT EXISTS market_data (
    id BIGSERIAL PRIMARY KEY,
    coin_id VARCHAR(100) NOT NULL REFERENCES coins(id) ON DELETE CASCADE,
    price_usd DECIMAL(30, 10),
    price_btc DECIMAL(30, 18),
    market_cap_usd DECIMAL(30, 2),
    market_cap_rank INTEGER,
    fully_diluted_valuation DECIMAL(30, 2),
    total_volume_24h DECIMAL(30, 2),
    high_24h DECIMAL(30, 10),
    low_24h DECIMAL(30, 10),
    price_change_24h DECIMAL(30, 10),
    price_change_percentage_24h DECIMAL(10, 4),
    price_change_percentage_7d DECIMAL(10, 4),
    price_change_percentage_30d DECIMAL(10, 4),
    market_cap_change_24h DECIMAL(30, 2),
    circulating_supply DECIMAL(30, 2),
    total_supply DECIMAL(30, 2),
    max_supply DECIMAL(30, 2),
    ath_usd DECIMAL(30, 10),
    ath_date TIMESTAMPTZ,
    atl_usd DECIMAL(30, 10),
    atl_date TIMESTAMPTZ,
    last_updated TIMESTAMPTZ,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create index for market data queries
CREATE INDEX IF NOT EXISTS idx_market_data_coin_time ON market_data(coin_id, recorded_at DESC);

-- Create price history table for charts
CREATE TABLE IF NOT EXISTS price_history (
    id BIGSERIAL PRIMARY KEY,
    coin_id VARCHAR(100) NOT NULL REFERENCES coins(id) ON DELETE CASCADE,
    timestamp TIMESTAMPTZ NOT NULL,
    price_usd DECIMAL(30, 10),
    market_cap_usd DECIMAL(30, 2),
    total_volume DECIMAL(30, 2),
    UNIQUE(coin_id, timestamp)
);

-- Create index for price history queries
CREATE INDEX IF NOT EXISTS idx_price_history_coin_time ON price_history(coin_id, timestamp DESC);

-- Create OHLC data table for candlestick charts
CREATE TABLE IF NOT EXISTS ohlc_data (
    id BIGSERIAL PRIMARY KEY,
    coin_id VARCHAR(100) NOT NULL REFERENCES coins(id) ON DELETE CASCADE,
    timestamp TIMESTAMPTZ NOT NULL,
    open DECIMAL(30, 10),
    high DECIMAL(30, 10),
    low DECIMAL(30, 10),
    close DECIMAL(30, 10),
    granularity VARCHAR(10) NOT NULL, -- '1h', '4h', '1d'
    UNIQUE(coin_id, timestamp, granularity)
);

-- Create index for OHLC queries
CREATE INDEX IF NOT EXISTS idx_ohlc_coin_time_gran ON ohlc_data(coin_id, timestamp DESC, granularity);

-- Create function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Create trigger for coins table
DROP TRIGGER IF EXISTS update_coins_updated_at ON coins;
CREATE TRIGGER update_coins_updated_at
    BEFORE UPDATE ON coins
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
