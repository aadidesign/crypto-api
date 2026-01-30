# Crypto API Dashboard

A production-grade cryptocurrency API backend built with **Rust** and **Go**, featuring real-time price streaming via WebSocket, comprehensive market data, and advanced caching strategies.

<img width="1335" height="715" alt="image" src="https://github.com/user-attachments/assets/74bf63e1-b516-4efc-a570-7da573f8b99b" />


[![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg)](https://www.rust-lang.org/)
[![Go](https://img.shields.io/badge/Go-1.21+-00ADD8.svg)](https://golang.org/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-16+-336791.svg)](https://www.postgresql.org/)
[![Redis](https://img.shields.io/badge/Redis-7+-DC382D.svg)](https://redis.io/)
[![Docker](https://img.shields.io/badge/Docker-Ready-2496ED.svg)](https://www.docker.com/)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

## Overview

This project provides a high-performance cryptocurrency data API with two implementations:

- **crypto-rust**: Primary implementation using Axum framework (recommended for production)
- **crypto-go**: Alternative implementation using Gin framework

Both implementations share the same API contract and can be used interchangeably.

## Features

### Core Functionality
- **Real-time Price Data**: WebSocket streaming for live cryptocurrency prices
- **Comprehensive Market Data**: Price, volume, market cap, ATH/ATL, supply metrics
- **Historical Data**: Price charts with customizable time ranges
- **OHLC Candlestick Data**: Perfect for trading chart visualizations
- **Global Market Statistics**: Total market cap, BTC dominance, active cryptos
- **Trending Coins**: Track what's popular in the crypto space
- **Search**: Find coins, exchanges, and categories

### Production Features
- **Multi-layer Caching**: Redis caching with intelligent TTL strategies
- **Rate Limiting**: Token bucket algorithm for API protection
- **Request Validation**: Input sanitization and validation
- **Structured Logging**: JSON logging with request tracing
- **Health Checks**: Dependency monitoring with latency metrics
- **Graceful Shutdown**: Clean connection handling
- **CORS Support**: Configurable cross-origin requests
- **Security Headers**: XSS, clickjacking, and content-type protection
- **Docker Ready**: Multi-stage builds for minimal images

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         Load Balancer                            │
└─────────────────────────────────────────────────────────────────┘
                              │
            ┌─────────────────┴─────────────────┐
            │                                   │
            ▼                                   ▼
┌───────────────────────┐         ┌───────────────────────┐
│    Rust API Server    │         │     Go API Server     │
│      (Port 8080)      │         │      (Port 8081)      │
│                       │         │                       │
│  ┌─────────────────┐  │         │  ┌─────────────────┐  │
│  │   REST API      │  │         │  │   REST API      │  │
│  │   WebSocket     │  │         │  │   WebSocket     │  │
│  │   Rate Limiter  │  │         │  │   Rate Limiter  │  │
│  │   Middleware    │  │         │  │   Middleware    │  │
│  └─────────────────┘  │         │  └─────────────────┘  │
└───────────┬───────────┘         └───────────┬───────────┘
            │                                   │
            └─────────────────┬─────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        │                     │                     │
        ▼                     ▼                     ▼
┌───────────────┐    ┌───────────────┐    ┌───────────────┐
│  PostgreSQL   │    │     Redis     │    │  CoinGecko    │
│   Database    │    │     Cache     │    │     API       │
└───────────────┘    └───────────────┘    └───────────────┘
```

## API Endpoints

### REST API (v1)

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/v1/health` | Health check with dependency status |
| `GET` | `/api/v1/ping` | Simple ping endpoint |
| `GET` | `/api/v1/coins` | List coins with market data |
| `GET` | `/api/v1/coins/:id` | Get detailed coin information |
| `GET` | `/api/v1/coins/:id/market` | Get coin market data |
| `GET` | `/api/v1/coins/:id/history` | Get historical price data |
| `GET` | `/api/v1/coins/:id/ohlc` | Get OHLC candlestick data |
| `GET` | `/api/v1/prices` | Get batch prices for multiple coins |
| `GET` | `/api/v1/global` | Get global market statistics |
| `GET` | `/api/v1/trending` | Get trending coins |
| `GET` | `/api/v1/exchanges` | List cryptocurrency exchanges |
| `GET` | `/api/v1/search` | Search coins, exchanges, categories |

### WebSocket

| Endpoint | Description |
|----------|-------------|
| `WS /ws/prices` | Real-time price updates stream |

#### WebSocket Message Types

```json
// Subscribe to coins
{"type": "subscribe", "data": {"coins": ["bitcoin", "ethereum"]}}

// Unsubscribe from coins
{"type": "unsubscribe", "data": {"coins": ["bitcoin"]}}

// Price update (server -> client)
{
  "type": "price_update",
  "data": {
    "coin_id": "bitcoin",
    "symbol": "btc",
    "price_usd": 45000.50,
    "price_change_24h": 2.5,
    "market_cap": 850000000000,
    "volume_24h": 25000000000,
    "timestamp": 1704067200000
  }
}
```

## Quick Start

### Prerequisites

- Docker & Docker Compose
- (Optional) Rust 1.75+ for local development
- (Optional) Go 1.21+ for local development

### Using Docker Compose (Recommended)

```bash
# Clone the repository
git clone https://github.com/yourusername/crypto-api.git
cd crypto-api

# Start all services
docker-compose up -d

# Check service health
curl http://localhost:8080/api/v1/health  # Rust API
curl http://localhost:8081/api/v1/health  # Go API
```

### Local Development - Rust

```bash
cd crypto-rust

# Copy environment file
cp .env.example .env

# Edit .env with your settings
# Ensure PostgreSQL and Redis are running

# Run migrations
cargo install sqlx-cli
sqlx migrate run

# Start the server
cargo run

# Or in release mode
cargo run --release
```

### Local Development - Go

```bash
cd crypto-go

# Copy environment file
cp .env.example .env

# Edit .env with your settings

# Download dependencies
go mod download

# Start the server
go run ./cmd/server
```

## Configuration

### Environment Variables

#### Server Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `SERVER__HOST` / `SERVER_HOST` | `0.0.0.0` | Server bind address |
| `SERVER__PORT` / `SERVER_PORT` | `8080` / `8081` | Server port |
| `SERVER__REQUEST_TIMEOUT_SECS` | `30` | Request timeout in seconds |

#### Database Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE__URL` / `DATABASE_URL` | - | PostgreSQL connection URL |
| `DATABASE__MAX_CONNECTIONS` | `10` | Maximum pool connections |
| `DATABASE__MIN_CONNECTIONS` | `2` | Minimum pool connections |

#### Redis Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `REDIS__URL` / `REDIS_URL` | - | Redis connection URL |
| `REDIS__POOL_SIZE` | `10` | Connection pool size |
| `REDIS__DEFAULT_TTL_SECS` | `300` | Default cache TTL |

#### CoinGecko Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `COINGECKO__BASE_URL` | `https://api.coingecko.com/api/v3` | API base URL |
| `COINGECKO__API_KEY` | - | Optional API key for higher limits |
| `COINGECKO__RATE_LIMIT_PER_MINUTE` | `30` | Rate limit for API calls |

#### Rate Limiting

| Variable | Default | Description |
|----------|---------|-------------|
| `RATE_LIMIT__REQUESTS_PER_SECOND` | `10` | Requests per second limit |
| `RATE_LIMIT__BURST_SIZE` | `20` | Burst size allowance |

## Caching Strategy

| Data Type | Cache TTL | Description |
|-----------|-----------|-------------|
| Coin Detail | 5 minutes | Full coin metadata |
| Market Data | 30 seconds | Live price data |
| Coins List | 1 minute | Paginated coin list |
| Price History | 5 minutes | Historical charts |
| OHLC Data | 5 minutes | Candlestick data |
| Trending | 5 minutes | Trending coins |
| Global Stats | 1 minute | Global market data |
| Search Results | 5 minutes | Search queries |

## API Response Format

### Success Response

```json
{
  "success": true,
  "data": { ... },
  "meta": {
    "page": 1,
    "per_page": 100,
    "total": 10000,
    "total_pages": 100
  }
}
```

### Error Response

```json
{
  "success": false,
  "error": {
    "code": "NOT_FOUND",
    "message": "Coin not found",
    "details": "The requested coin ID does not exist"
  }
}
```

### Error Codes

| Code | HTTP Status | Description |
|------|-------------|-------------|
| `BAD_REQUEST` | 400 | Invalid request parameters |
| `NOT_FOUND` | 404 | Resource not found |
| `VALIDATION_ERROR` | 422 | Input validation failed |
| `RATE_LIMITED` | 429 | Too many requests |
| `INTERNAL_ERROR` | 500 | Server error |
| `EXTERNAL_API_ERROR` | 502 | CoinGecko API error |
| `TIMEOUT` | 504 | Request timeout |

## Database Schema

### Coins Table
Stores cryptocurrency metadata including name, symbol, description, links, and platform information.

### Market Data Table
Captures point-in-time market snapshots for historical analysis.

### Price History Table
Stores time-series price data for chart generation.

### OHLC Data Table
Stores candlestick data with configurable granularity (1h, 4h, 1d).

## Performance Considerations

### Rust Implementation
- Zero-cost abstractions
- Async I/O with Tokio
- Memory-safe without garbage collection
- SQLx compile-time query verification

### Go Implementation
- Goroutine-based concurrency
- Efficient garbage collection
- Fast compilation and deployment

### Both Implementations
- Connection pooling for database and Redis
- Request batching where applicable
- Intelligent cache invalidation
- Rate limiting to protect upstream APIs

## Monitoring

### Health Check Response

```json
{
  "success": true,
  "data": {
    "status": "healthy",
    "version": "1.0.0",
    "timestamp": "2024-01-15T10:30:00Z",
    "dependencies": {
      "database": {"status": "healthy", "latency_ms": 2},
      "redis": {"status": "healthy", "latency_ms": 1},
      "coingecko": {"status": "healthy", "latency_ms": 150}
    }
  }
}
```

### Logging

Both implementations support structured JSON logging:

```json
{
  "timestamp": "2024-01-15T10:30:00Z",
  "level": "INFO",
  "request_id": "abc-123",
  "method": "GET",
  "path": "/api/v1/coins",
  "status": 200,
  "duration_ms": 45
}
```

## Security

- Input validation on all endpoints
- SQL injection prevention (parameterized queries)
- XSS protection headers
- Rate limiting per IP
- No sensitive data in error responses
- Non-root container execution

## Deployment

### Production Checklist

- [ ] Set strong database passwords
- [ ] Configure proper rate limits
- [ ] Enable HTTPS/TLS termination
- [ ] Set up monitoring and alerting
- [ ] Configure log aggregation
- [ ] Set up database backups
- [ ] Configure health check endpoints in load balancer

### Scaling

- Horizontal scaling supported (stateless design)
- Use read replicas for database scaling
- Redis cluster for cache scaling
- Consider CDN for static responses

## Testing

### Rust
```bash
cd crypto-rust
cargo test
```

### Go
```bash
cd crypto-go
go test ./...
```

## Project Structure

```
crypto-api/
├── crypto-rust/                 # Rust implementation
│   ├── src/
│   │   ├── api/                # HTTP handlers & routing
│   │   ├── cache/              # Redis caching layer
│   │   ├── config/             # Configuration management
│   │   ├── external/           # CoinGecko API client
│   │   ├── models/             # Data structures
│   │   ├── repositories/       # Database operations
│   │   ├── services/           # Business logic
│   │   ├── utils/              # Error handling
│   │   └── websocket/          # WebSocket handling
│   ├── migrations/             # SQL migrations
│   ├── Cargo.toml
│   └── Dockerfile
│
├── crypto-go/                   # Go implementation
│   ├── cmd/server/             # Entry point
│   ├── internal/
│   │   ├── api/                # HTTP handlers & routing
│   │   ├── cache/              # Redis caching layer
│   │   ├── config/             # Configuration management
│   │   ├── external/           # CoinGecko API client
│   │   ├── models/             # Data structures
│   │   └── websocket/          # WebSocket handling
│   ├── go.mod
│   └── Dockerfile
│
├── docker-compose.yml          # Container orchestration
└── README.md                   # Documentation
```

## Tech Stack

### Rust Implementation
- **Framework**: Axum 0.7
- **Async Runtime**: Tokio
- **Database**: SQLx with PostgreSQL
- **Cache**: redis-rs
- **HTTP Client**: reqwest
- **Serialization**: serde
- **Logging**: tracing

### Go Implementation
- **Framework**: Gin 1.9
- **Database**: pgx v5
- **Cache**: go-redis v9
- **HTTP Client**: net/http
- **WebSocket**: gorilla/websocket
- **Logging**: zerolog

## Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [CoinGecko](https://www.coingecko.com/) for providing the cryptocurrency data API
- The Rust and Go communities for excellent tooling and libraries
