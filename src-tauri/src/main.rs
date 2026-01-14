mod api;
mod auth;
mod db;
mod models;
mod commands;
mod storage;
mod metadata;

use tower_http::cors::{CorsLayer, Any};
use tower_http::trace::TraceLayer;
use tower_http::services::ServeDir;
use tracing_subscriber;
use std::net::SocketAddr;
use axum::http::{header, Method};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Verify JWT_SECRET is set
    std::env::var("JWT_SECRET")
        .expect("JWT_SECRET must be set in environment variables (.env file)");

    tracing::info!("Environment variables loaded successfully");

    // Initialize database
    let db = db::Database::new(None)?;

    // Initialize storage manager
    let storage = storage::StorageManager::new(None)?;

    // Create app state
    let state = api::AppState { db, storage };

    // Create file serving service for media
    let serve_media = ServeDir::new("./data/media");

    // Create API router
    let app = api::create_router(state)
        .nest_service("/media", serve_media)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::DELETE,
                    Method::OPTIONS,
                ])
                .allow_headers([
                    header::CONTENT_TYPE,
                    header::AUTHORIZATION,
                ])
                .allow_credentials(false)
        )
        .layer(TraceLayer::new_for_http());

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("Server listening on http://{}", addr);
    tracing::info!("Media files served at http://{}/media/", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
