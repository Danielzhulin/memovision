use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use std::path::PathBuf;
use tempfile::NamedTempFile;
use tokio::io::AsyncWriteExt;

use crate::auth::AuthUser;
use crate::db::{queries, Database};
use crate::metadata::exif;
use crate::models::{MediaItem, MediaType};
use crate::storage::StorageManager;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub storage: StorageManager,
}

pub async fn upload_media(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<MediaItem>, (StatusCode, String)> {
    let mut temp_file: Option<NamedTempFile> = None;
    let mut original_filename = String::from("unknown");

    // Process multipart form data
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Failed to read field: {}", e)))?
    {
        let name = field.name().unwrap_or("").to_string();

        if name == "file" {
            original_filename = field
                .file_name()
                .unwrap_or("unknown")
                .to_string();

            // Create temporary file
            let tmp = NamedTempFile::new()
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to create temp file: {}", e)))?;

            let tmp_path = tmp.path().to_path_buf();

            // Write uploaded data to temp file
            let data = field
                .bytes()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Failed to read file data: {}", e)))?;

            let mut file = tokio::fs::File::create(&tmp_path)
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to open temp file: {}", e)))?;

            file.write_all(&data)
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to write file: {}", e)))?;

            file.sync_all()
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to sync file: {}", e)))?;

            temp_file = Some(tmp);
        }
    }

    let temp_file = temp_file
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "No file provided".to_string()))?;

    // Get file metadata
    let temp_path = temp_file.path();
    let file_size = std::fs::metadata(temp_path)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to get file metadata: {}", e)))?
        .len() as i64;

    // Detect media type
    let media_type = StorageManager::detect_media_type(&original_filename);

    // Store file in organized structure
    let created_at = Utc::now();
    let (_full_path, relative_path) = state
        .storage
        .store_file(temp_path, &original_filename, created_at)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to store file: {}", e)))?;

    // Generate thumbnail for images
    let thumbnail_path = if media_type == MediaType::Image {
        let full_path = state.storage.get_full_path(&relative_path);
        match state.storage.generate_thumbnail(&full_path, 300) {
            Ok(thumb_path) => {
                // Store relative path from base
                Some(
                    thumb_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| format!("thumbnails/{}", n))
                        .unwrap_or_default(),
                )
            }
            Err(e) => {
                tracing::warn!("Failed to generate thumbnail: {}", e);
                None
            }
        }
    } else {
        None
    };

    // Extract EXIF data for images
    let (exif_json, latitude, longitude, exif_width, exif_height, actual_created_at) = if media_type == MediaType::Image {
        let full_path = state.storage.get_full_path(&relative_path);
        match exif::extract_exif(&full_path) {
            Ok(exif_data) => {
                let json = exif_data.to_json().ok();
                let lat = exif_data.latitude;
                let lon = exif_data.longitude;
                let w = exif_data.width.map(|v| v as i32);
                let h = exif_data.height.map(|v| v as i32);

                // Use EXIF date_taken if available, otherwise use current time
                let created = exif_data.date_taken.unwrap_or(created_at);

                tracing::info!("Extracted EXIF data: GPS({:?}, {:?}), Camera: {:?} {:?}, Dimensions: {:?}x{:?}",
                    lat, lon, exif_data.camera_make, exif_data.camera_model, w, h);

                (json, lat, lon, w, h, created)
            }
            Err(e) => {
                tracing::warn!("Failed to extract EXIF data: {}", e);
                (None, None, None, None, None, created_at)
            }
        }
    } else {
        (None, None, None, None, None, created_at)
    };

    // Get image dimensions - prefer EXIF dimensions, fallback to image crate
    let (width, height) = if media_type == MediaType::Image {
        match (exif_width, exif_height) {
            (Some(w), Some(h)) => (Some(w), Some(h)),
            _ => {
                // Fallback to image crate if EXIF doesn't have dimensions
                let full_path = state.storage.get_full_path(&relative_path);
                match image::image_dimensions(&full_path) {
                    Ok((w, h)) => (Some(w as i32), Some(h as i32)),
                    Err(_) => (None, None),
                }
            }
        }
    } else {
        (None, None)
    };

    // Create media item in database
    let media_item = MediaItem {
        id: None,
        filename: original_filename.clone(),
        file_path: relative_path,
        media_type,
        file_size,
        created_at: actual_created_at.timestamp(),
        imported_at: Utc::now().timestamp(),
        latitude,
        longitude,
        exif_data: exif_json,
        thumbnail_path,
        width,
        height,
        duration: None,
        user_id: auth.user_id,
    };

    let conn = state.db.get_connection();
    let conn = conn.lock().unwrap();

    let id = queries::insert_media_item(&conn, &media_item)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to save to database: {}", e)))?;

    let mut created_item = media_item;
    created_item.id = Some(id);

    Ok(Json(created_item))
}
