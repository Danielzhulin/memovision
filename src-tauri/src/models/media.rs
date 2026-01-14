use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: Option<i64>,
    pub filename: String,
    pub file_path: String,
    pub media_type: MediaType,
    pub file_size: i64,
    pub created_at: i64,      // Unix timestamp
    pub imported_at: i64,     // Unix timestamp
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub exif_data: Option<String>, // JSON blob
    pub thumbnail_path: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub duration: Option<i32>, // For videos (seconds)
    pub user_id: i64,         // Foreign key to users table
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Image,
    Video,
}

impl MediaType {
    pub fn as_str(&self) -> &str {
        match self {
            MediaType::Image => "image",
            MediaType::Video => "video",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "image" => Some(MediaType::Image),
            "video" => Some(MediaType::Video),
            _ => None,
        }
    }
}

impl MediaItem {
    pub fn new(filename: String, file_path: String, media_type: MediaType, file_size: i64, user_id: i64) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id: None,
            filename,
            file_path,
            media_type,
            file_size,
            created_at: now,
            imported_at: now,
            latitude: None,
            longitude: None,
            exif_data: None,
            thumbnail_path: None,
            width: None,
            height: None,
            duration: None,
            user_id,
        }
    }
}
