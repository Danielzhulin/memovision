use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post, delete},
    Json, Router,
};

use crate::api::AppState;
use crate::auth::AuthUser;
use crate::db::queries;
use crate::models::Tag;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_all_tags).post(create_tag))
        .route("/:id", get(get_tag_by_id).delete(delete_tag))
        .route("/:id/media", get(get_media_for_tag))
}

// GET /api/tags - Get all tags
async fn get_all_tags(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Tag>>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::get_all_tags(&conn, auth.user_id) {
        Ok(tags) => Ok(Json(tags)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// GET /api/tags/:id - Get single tag
async fn get_tag_by_id(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::get_tag_by_id(&conn, id, auth.user_id) {
        Ok(Some(tag)) => Ok(Json(tag)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "Tag not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// POST /api/tags - Create new tag
async fn create_tag(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(mut tag): Json<Tag>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    // Set user_id from authenticated user
    tag.user_id = auth.user_id;

    match queries::insert_tag(&conn, &tag) {
        Ok(id) => {
            let mut created_tag = tag;
            created_tag.id = Some(id);
            Ok(Json(created_tag))
        }
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// DELETE /api/tags/:id - Delete tag
async fn delete_tag(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::delete_tag(&conn, id, auth.user_id) {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

// GET /api/tags/:id/media - Get all media items with this tag
async fn get_media_for_tag(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<crate::models::MediaItem>>, (StatusCode, String)> {
    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    match queries::get_media_by_tags(&conn, &[id], auth.user_id) {
        Ok(media) => Ok(Json(media)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}
