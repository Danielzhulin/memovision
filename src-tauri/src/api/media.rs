use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, delete, post},
    Json, Router,
};
use serde::Deserialize;

use crate::api::AppState;
use crate::auth::AuthUser;
use crate::db::queries;
use crate::models::MediaItem;

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct DateRangeParams {
    start_date: i64,
    end_date: i64,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all_media))
        .route("/:id", get(get_media_by_id).delete(delete_media))
        .route("/:id/tags/:tag_id", post(add_tag_to_media).delete(remove_tag_from_media))
        .route("/:id/tags", get(get_tags_for_media))
        .route("/search/date", get(search_by_date))
}

// GET /api/media - Get all media items
async fn get_all_media(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<Vec<MediaItem>>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::get_all_media_items(&conn, auth.user_id, params.limit, params.offset) {
        Ok(items) => Ok(Json(items)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// GET /api/media/:id - Get single media item
async fn get_media_by_id(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<MediaItem>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::get_media_item_by_id(&conn, id, auth.user_id) {
        Ok(Some(item)) => Ok(Json(item)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "Media item not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// DELETE /api/media/:id - Delete media item
async fn delete_media(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    // Get media item to find file paths (and verify ownership)
    let media_item = match queries::get_media_item_by_id(&conn, id, auth.user_id) {
        Ok(Some(item)) => item,
        Ok(None) => return Err((StatusCode::NOT_FOUND, "Media item not found".to_string())),
        Err(e) => return Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    };

    // Delete from database first
    match queries::delete_media_item(&conn, id, auth.user_id) {
        Ok(_) => {
            // Delete files from storage
            let file_path = state.storage.get_full_path(&media_item.file_path);
            let thumb_path = media_item.thumbnail_path.as_ref().map(|p| state.storage.get_full_path(p));

            if let Err(e) = state.storage.delete_file(&file_path, thumb_path.as_deref()) {
                tracing::warn!("Failed to delete files for media {}: {}", id, e);
            }

            Ok(StatusCode::NO_CONTENT)
        }
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// GET /api/media/search/date?start_date=X&end_date=Y - Search by date range
async fn search_by_date(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<DateRangeParams>,
) -> Result<Json<Vec<MediaItem>>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::search_media_by_date_range(&conn, auth.user_id, params.start_date, params.end_date) {
        Ok(items) => Ok(Json(items)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// POST /api/media/:id/tags/:tag_id - Add tag to media item
async fn add_tag_to_media(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path((media_id, tag_id)): Path<(i64, i64)>,
) -> Result<StatusCode, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::add_tag_to_media(&conn, media_id, tag_id) {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// DELETE /api/media/:id/tags/:tag_id - Remove tag from media item
async fn remove_tag_from_media(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path((media_id, tag_id)): Path<(i64, i64)>,
) -> Result<StatusCode, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::remove_tag_from_media(&conn, media_id, tag_id) {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// GET /api/media/:id/tags - Get all tags for a media item
async fn get_tags_for_media(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(media_id): Path<i64>,
) -> Result<Json<Vec<crate::models::Tag>>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::get_tags_for_media(&conn, media_id, auth.user_id) {
        Ok(tags) => Ok(Json(tags)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}
