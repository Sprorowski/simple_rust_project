use axum::{
    extract::Query,
    http::StatusCode,
    response::Json,
    Json as JsonExtractor,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct HelloResponse {
    pub message: String,
    pub name: Option<String>,
}

#[derive(Deserialize)]
pub struct HelloQuery {
    pub name: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct EchoRequest {
    pub message: String,
}

#[derive(Serialize)]
pub struct EchoResponse {
    pub echo: String,
    pub timestamp: String,
}

/// Health check endpoint
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "OK".to_string(),
        message: "Rust server is running! 222".to_string(),
    })
}

/// Hello endpoint with optional name parameter
pub async fn hello(Query(params): Query<HelloQuery>) -> Json<HelloResponse> {
    let name = params.name.unwrap_or_else(|| "World".to_string());
    Json(HelloResponse {
        message: format!("Hello, {}!", name),
        name: Some(name),
    })
}

/// Echo endpoint that returns the message with a timestamp
pub async fn echo(JsonExtractor(payload): JsonExtractor<EchoRequest>) -> Result<Json<EchoResponse>, StatusCode> {
    let timestamp = chrono::Utc::now().to_rfc3339();
    
    Ok(Json(EchoResponse {
        echo: payload.message,
        timestamp,
    }))
}
