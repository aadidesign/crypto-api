use crypto_api::{
    api::{create_router, handlers::health::AppState},
    cache::CacheClient,
    config::Settings,
    external::CoinGeckoClient,
    repositories::{create_pool, run_migrations, CoinRepository, MarketRepository},
    services::{CoinService, MarketService, SyncService},
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::signal;
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // Load configuration
    let settings = Settings::load()?;

    // Initialize logging
    init_logging(&settings);

    info!("Starting Crypto API server...");
    info!("Version: {}", env!("CARGO_PKG_VERSION"));

    // Initialize database pool
    info!("Connecting to database...");
    let db_pool = create_pool(&settings.database).await?;

    // Run migrations
    info!("Running database migrations...");
    run_migrations(&db_pool).await?;

    // Initialize Redis cache
    info!("Connecting to Redis...");
    let cache = Arc::new(CacheClient::new(&settings.redis).await?);

    // Initialize CoinGecko client
    info!("Initializing CoinGecko client...");
    let coingecko = Arc::new(CoinGeckoClient::new(&settings.coingecko)?);

    // Initialize repositories
    let coin_repo = CoinRepository::new(db_pool.clone());
    let market_repo = MarketRepository::new(db_pool.clone());

    // Initialize services
    let coin_service = Arc::new(CoinService::new(
        coingecko.clone(),
        cache.clone(),
        coin_repo,
    ));
    let market_service = Arc::new(MarketService::new(
        coingecko.clone(),
        cache.clone(),
        market_repo,
    ));
    let sync_service = Arc::new(SyncService::new(coingecko.clone()));

    // Add default coin subscriptions for WebSocket
    sync_service.add_default_subscriptions();

    // Create application state
    let state = AppState {
        coingecko,
        cache,
        market_service,
        coin_service,
        sync_service: sync_service.clone(),
    };

    // Start background price sync
    let sync_service_clone = sync_service.clone();
    tokio::spawn(async move {
        sync_service_clone.start_price_sync(30).await;
    });

    // Create router
    let app = create_router(state, &settings);

    // Create listener
    let addr = settings.server.address();
    let listener = TcpListener::bind(&addr).await?;

    info!("Server listening on http://{}", addr);
    info!("API documentation: http://{}/api/v1/health", addr);
    info!("WebSocket endpoint: ws://{}/ws/prices", addr);

    // Start server with graceful shutdown
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal(settings.server.graceful_shutdown_timeout_secs))
        .await?;

    info!("Server shut down gracefully");

    Ok(())
}

fn init_logging(settings: &Settings) {
    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(&settings.logging.level))
        .unwrap_or_else(|_| EnvFilter::new("info"));

    let subscriber = tracing_subscriber::registry().with(filter);

    match settings.logging.format.as_str() {
        "json" => {
            subscriber
                .with(tracing_subscriber::fmt::layer().json())
                .init();
        }
        _ => {
            subscriber
                .with(tracing_subscriber::fmt::layer().pretty())
                .init();
        }
    }
}

async fn shutdown_signal(timeout_secs: u64) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, initiating graceful shutdown...");
        },
        _ = terminate => {
            info!("Received SIGTERM, initiating graceful shutdown...");
        },
    }

    // Give services time to complete in-flight requests
    info!("Waiting {} seconds for connections to close...", timeout_secs);
    tokio::time::sleep(tokio::time::Duration::from_secs(timeout_secs)).await;
}
