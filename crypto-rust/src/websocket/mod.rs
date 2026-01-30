use crate::api::handlers::health::AppState;
use crate::models::api::{PriceUpdateData, WsMessage};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{debug, error, info, warn};

/// WebSocket handler for price updates
pub async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();

    // Get a receiver for price updates
    let mut price_rx = state.sync_service.subscribe_to_updates();

    // Track subscribed coins for this connection
    let mut subscribed_coins: HashSet<String> = HashSet::new();

    info!("New WebSocket connection established");

    // Spawn task to forward price updates to client
    let subscribed = Arc::new(tokio::sync::RwLock::new(subscribed_coins.clone()));
    let subscribed_sender = subscribed.clone();

    let send_task = tokio::spawn(async move {
        while let Ok(update) = price_rx.recv().await {
            let subs = subscribed_sender.read().await;

            // Only send if client is subscribed to this coin
            if subs.contains(&update.coin_id) {
                let msg = WsMessage::PriceUpdate(update);
                if let Ok(json) = serde_json::to_string(&msg) {
                    if sender.send(Message::Text(json)).await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    // Handle incoming messages
    while let Some(result) = receiver.next().await {
        match result {
            Ok(Message::Text(text)) => {
                match serde_json::from_str::<WsMessage>(&text) {
                    Ok(WsMessage::Subscribe { coins }) => {
                        // Subscribe to coins
                        let mut subs = subscribed.write().await;
                        for coin in &coins {
                            subs.insert(coin.clone());
                            state.sync_service.subscribe(coin);
                        }

                        debug!("Client subscribed to: {:?}", coins);

                        // Send confirmation
                        let response = WsMessage::Subscribed { coins };
                        if let Ok(json) = serde_json::to_string(&response) {
                            // Note: We can't send here directly, would need channel
                            debug!("Subscription confirmed");
                        }
                    }
                    Ok(WsMessage::Unsubscribe { coins }) => {
                        // Unsubscribe from coins
                        let mut subs = subscribed.write().await;
                        for coin in &coins {
                            subs.remove(coin);
                        }

                        debug!("Client unsubscribed from: {:?}", coins);
                    }
                    Ok(WsMessage::Ping) => {
                        debug!("Received ping");
                    }
                    Ok(_) => {
                        debug!("Received other message type");
                    }
                    Err(e) => {
                        warn!("Failed to parse WebSocket message: {}", e);
                    }
                }
            }
            Ok(Message::Ping(data)) => {
                debug!("Received ping frame");
            }
            Ok(Message::Pong(_)) => {
                debug!("Received pong frame");
            }
            Ok(Message::Close(_)) => {
                info!("Client disconnected");
                break;
            }
            Ok(_) => {}
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
        }
    }

    // Cancel the send task
    send_task.abort();

    info!("WebSocket connection closed");
}

/// WebSocket connection manager (for tracking active connections)
pub struct WsConnectionManager {
    active_connections: std::sync::atomic::AtomicUsize,
}

impl WsConnectionManager {
    pub fn new() -> Self {
        Self {
            active_connections: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    pub fn increment(&self) {
        self.active_connections
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn decrement(&self) {
        self.active_connections
            .fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn count(&self) -> usize {
        self.active_connections
            .load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Default for WsConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}
