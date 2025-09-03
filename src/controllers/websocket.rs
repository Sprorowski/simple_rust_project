use axum::{
    extract::{WebSocketUpgrade, ws::{WebSocket, Message}},
    response::Response,
};
use futures_util::{sink::SinkExt, stream::StreamExt};
use tracing::{info, error};

/// WebSocket handler that upgrades HTTP connections to WebSocket
pub async fn websocket_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_socket)
}

/// Handle individual WebSocket connections
async fn handle_socket(mut socket: WebSocket) {
    info!("New WebSocket connection established");

    // Send a welcome message
    if socket
        .send(Message::Text("Welcome to the WebSocket server!".to_string()))
        .await
        .is_err()
    {
        error!("Failed to send welcome message");
        return;
    }

    // Handle incoming messages
    while let Some(msg) = socket.recv().await {
        match msg {
            Ok(Message::Text(text)) => {
                info!("Received text message: {}", text);
                
                // Echo the message back with a timestamp
                let response = format!("Echo: {} (received at {})", text, chrono::Utc::now().to_rfc3339());
                
                if socket.send(Message::Text(response)).await.is_err() {
                    error!("Failed to send response");
                    break;
                }
            }
            Ok(Message::Binary(data)) => {
                info!("Received binary message of {} bytes", data.len());
                
                // Echo binary data back
                if socket.send(Message::Binary(data)).await.is_err() {
                    error!("Failed to send binary response");
                    break;
                }
            }
            Ok(Message::Ping(ping)) => {
                info!("Received ping");
                if socket.send(Message::Pong(ping)).await.is_err() {
                    error!("Failed to send pong");
                    break;
                }
            }
            Ok(Message::Pong(_)) => {
                info!("Received pong");
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket connection closed by client");
                break;
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
        }
    }

    info!("WebSocket connection terminated");
}
