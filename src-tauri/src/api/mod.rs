pub mod media;
pub mod tags;
pub mod health;
pub mod upload;

use axum::{
    Router,
    routing::{get, post},
};
pub use upload::AppState;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/api/upload", post(upload::upload_media))
        .nest("/api/media", media::routes())
        .nest("/api/tags", tags::routes())
        .with_state(state)
}
