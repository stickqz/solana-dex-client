use dashmap::DashMap;
use futures::{SinkExt, StreamExt};
use once_cell::sync::Lazy;
use serde_json::{Value, json};
use spdlog::prelude::*;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;
use tokio::sync::mpsc;
use tokio_tungstenite::{accept_async, tungstenite::Message};
use tokio::time::{timeout, Duration};

#[derive(Debug, Clone)]
struct Subscription {
    channel: String,
    account_name: String,
}

#[derive(Debug)]
struct WebSocketSession {
    subscriptions: Vec<Subscription>,
    sender: mpsc::Sender<Value>,
}

impl WebSocketSession {
    fn is_subscribed_to(&self, channel: &str, account_name: &str) -> bool {
        self.subscriptions.iter().any(|sub| {
            sub.channel == channel && sub.account_name == account_name
        })
    }
}

pub struct WebSocketServer {
    sessions: Arc<DashMap<String, WebSocketSession>>,
}

impl WebSocketServer {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(DashMap::new()),
        }
    }

    pub async fn start(&self, addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let listener = TcpListener::bind(addr).await?;
        info!("WebSocket server listening on {}", addr);

        let sessions = self.sessions.clone();

        loop {
            let (stream, addr) = listener.accept().await?;
            debug!("New WebSocket connection from: {}", addr);

            let sessions = sessions.clone();

            tokio::spawn(async move {
                if let Err(e) = Self::handle_connection(stream, sessions).await {
                    error!("WebSocket connection error: {}", e);
                }
            });
        }
    }

    async fn handle_connection(
        stream: TcpStream,
        sessions: Arc<DashMap<String, WebSocketSession>>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let ws_stream = accept_async(stream).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        // Create a channel for this connection
        let (tx, mut rx) = mpsc::channel::<Value>(1000);
        let connection_id = format!(
            "conn_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis()
        );

        // Insert session
        sessions.insert(
            connection_id.clone(),
            WebSocketSession {
                subscriptions: Vec::new(),
                sender: tx.clone(),
            },
        );
        debug!(
            "Added WebSocket session: {} (total sessions: {})",
            connection_id,
            sessions.len()
        );

        // Handle incoming messages from the client
        let sessions_clone = sessions.clone();
        let connection_id_clone = connection_id.clone();
        let client_tx = tx.clone();

        let receive_task = tokio::spawn(async move {
            while let Some(msg) = ws_receiver.next().await {
                let text = match msg {
                    Ok(Message::Text(t)) => t,
                    Ok(Message::Close(_)) => {
                        debug!("WebSocket connection closed: {}", connection_id_clone);
                        break;
                    }
                    Err(e) => {
                        error!("WebSocket error: {}", e);
                        break;
                    }
                    _ => continue,
                };

                let data: Value = match serde_json::from_str(&text) {
                    Ok(d) => d,
                    Err(_) => continue, // skip invalid JSON
                };

                let op = match data.get("op").and_then(|v| v.as_str()) {
                    Some(op) if op == "subscribe" => op,
                    _ => continue, // ignore anything else
                };

                match op {
                    "subscribe" => {
                        let channel = match data.get("channel").and_then(|v| v.as_str()) {
                            Some(c) => c,
                            None => continue,
                        };

                        if channel != "responses" {
                            continue; // only handle responses channel
                        }

                        let account_name = data
                            .get("account_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown")
                            .to_string();

                        // Add subscription
                        if let Some(mut session) = sessions_clone.get_mut(&connection_id_clone) {
                            session.subscriptions.push(Subscription {
                                channel: channel.to_string(),
                                account_name: account_name.clone(),
                            });
                            info!(
                                "Added subscription for session {}: channel={}, account={}",
                                connection_id_clone, channel, account_name
                            );
                        }

                        // Send confirmation
                        let response = json!({
                            "subscribe_success": {
                                "channel": channel,
                                "account_name": account_name,
                                "status": "success",
                                "timestamp": chrono::Utc::now().to_rfc3339()
                            }
                        });
                        let _ = client_tx.send(response).await;
                    }
                    _ => {
                        continue;
                    }
                }
            }

            // Remove session when done
            sessions_clone.remove(&connection_id_clone);
            info!(
                "Removed WebSocket session: {} (total sessions: {})",
                connection_id_clone,
                sessions_clone.len()
            );
        });

        // Handle outgoing messages to the client
        let send_timeout = Duration::from_secs(5);
        let send_task = tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let message = Message::Text(msg.to_string().into());
                match timeout(send_timeout, ws_sender.send(message)).await {
                    Ok(Ok(_)) => {}, // Message sent successfully
                    Ok(Err(e)) => {
                        error!("Failed to send message: {}", e);
                        break;
                    }
                    Err(_) => {
                        error!("Send message timed out");
                        break;
                    }
                }
            }
        });

        // Wait for either task to complete
        tokio::select! {
            _ = receive_task => {},
            _ = send_task => {},
        }

        Ok(())
    }

    pub async fn broadcast_to_subscribers(
        &self,
        channel: &str,
        account_name: &str,
        message: &Value,
    ) {
        // Collect recipients first to avoid holding the lock while sending
        let mut recipients: Vec<(String, mpsc::Sender<Value>)> = Vec::new();

        for entry in self.sessions.iter() {
            let session_id = entry.key().clone();
            let session_ref = entry.value();

            let should_send = match channel {
                "responses" => session_ref.is_subscribed_to("responses", account_name),
                _ => false,
            };

            if should_send {
                recipients.push((session_id, session_ref.sender.clone()));
            }
        }

        for (session_id, sender) in recipients {
            match sender.try_send(message.clone()) {
                Ok(()) => {}
                Err(e) => {
                    error!(
                        "Failed try_send to session {}: {:?}. Removing session.",
                        session_id, e
                    );
                    self.sessions.remove(&session_id);
                }
            }
        }
    }
}

// Global WebSocket server instance
static WEBSOCKET_SERVER: Lazy<Arc<RwLock<WebSocketServer>>> =
    Lazy::new(|| Arc::new(RwLock::new(WebSocketServer::new())));

// Channel for sending messages from sync context to async context
static BROADCAST_CHANNEL: Lazy<Arc<RwLock<Option<mpsc::Sender<Value>>>>> =
    Lazy::new(|| Arc::new(RwLock::new(None)));

pub async fn init_websocket_server() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Create a channel for broadcasting
    let (tx, mut rx) = mpsc::channel::<Value>(10000);

    // Store the sender globally
    {
        let mut channel_guard = BROADCAST_CHANNEL.write().await;
        *channel_guard = Some(tx);
    }

    // Start the server in a background task
    let server = WEBSOCKET_SERVER.clone();

    tokio::spawn(async move {
        let server_guard = server.read().await;
        match server_guard.start("0.0.0.0:9003").await {
            Ok(_) => info!("WebSocket server started successfully"),
            Err(e) => error!("WebSocket server error: {}", e),
        }
    });

    // Start a task to handle broadcasts from sync context
    let server_clone = WEBSOCKET_SERVER.clone();
    tokio::spawn(async move {
        while let Some(update_data) = rx.recv().await {
            let server = server_clone.clone();
            let server_guard = server.read().await;

            let account_name = update_data
                .get("account_name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();

            server_guard
                .broadcast_to_subscribers("responses", &account_name, &update_data)
                .await;
        }
    });

    Ok(())
}

// Synchronous version for use from non-async contexts
pub fn broadcast_to_websocket_clients_sync(update_data: Value) {
    if let Ok(channel_guard) = BROADCAST_CHANNEL.try_read() {
        if let Some(sender) = &*channel_guard {
            let _ = sender.try_send(update_data);
        } else {
            debug!("No broadcast sender available");
        }
    } else {
        error!("Failed to acquire broadcast channel lock");
    }
}
