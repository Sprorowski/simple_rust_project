use axum::{
    routing::get,
    Router,
};
use crate::controllers::websocket;

/// Create WebSocket routes
pub fn create_routes() -> Router {
    Router::new()
        .route("/ws", get(websocket::websocket_handler))
}
