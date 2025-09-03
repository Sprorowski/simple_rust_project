mod controllers;
mod routes;

use axum::Router;
use tower_http::cors::CorsLayer;
use tracing::info;



#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    // Build our application with routes
    let app = Router::new()
        .merge(routes::api::create_routes())
        .merge(routes::websocket::create_routes())
        .layer(CorsLayer::permissive());

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    
    info!("Starting server on {}", addr);

    match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => {
            info!("Server listening on http://{}", addr);
            println!("Server listening on http://{}", addr);
            axum::serve(listener, app).await.unwrap();
        }
        Err(e) => {
            eprintln!("Failed to bind to {}: {}", addr, e);
            info!("Failed to bind to {}: {}", addr, e);
            std::process::exit(1);
        }
    }
}
