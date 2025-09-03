use axum::{
    routing::{get, post},
    Router,
};
use crate::controllers::api;

/// Create API routes
pub fn create_routes() -> Router {
    Router::new()
        .route("/health", get(api::health))
        .route("/hello", get(api::hello))
        .route("/echo", post(api::echo))
}
