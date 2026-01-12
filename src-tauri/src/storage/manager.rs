use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use image::imageops::FilterType;
use image::GenericImageView;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Clone)]
pub struct StorageManager {
    base_path: PathBuf,
    thumbnail_path: PathBuf,
}

impl StorageManager {
    pub fn new(base_path: Option<PathBuf>) -> Result<Self> {
        let base = base_path.unwrap_or_else(|| PathBuf::from("./data/media"));
        let thumbnail = base.join("thumbnails");

        // Create directories if they don't exist
        std::fs::create_dir_all(&base)?;
        std::fs::create_dir_all(&thumbnail)?;

        Ok(Self {
            base_path: base,
            thumbnail_path: thumbnail,
        })
    }

    /// Store a file with date-based organization: {base}/YYYY/MM/DD/filename
    pub fn store_file(
        &self,
        source_path: &Path,
        original_filename: &str,
        created_at: DateTime<Utc>,
    ) -> Result<(PathBuf, String)> {
        // Create date-based directory structure
        let year = created_at.format("%Y").to_string();
        let month = created_at.format("%m").to_string();
        let day = created_at.format("%d").to_string();

        let target_dir = self.base_path.join(&year).join(&month).join(&day);
        std::fs::create_dir_all(&target_dir)?;

        // Generate unique filename to avoid conflicts
        let extension = Path::new(original_filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("bin");

        let unique_filename = format!("{}_{}.{}",
            created_at.timestamp(),
            Uuid::new_v4().to_string().split('-').next().unwrap(),
            extension
        );

        let target_path = target_dir.join(&unique_filename);

        // Copy file to target location
        std::fs::copy(source_path, &target_path)
            .context("Failed to copy file to storage")?;

        // Return both absolute path and relative path from base
        let relative_path = format!("{}/{}/{}/{}", year, month, day, unique_filename);

        Ok((target_path, relative_path))
    }

    /// Generate thumbnail for an image
    pub fn generate_thumbnail(
        &self,
        image_path: &Path,
        max_size: u32,
    ) -> Result<PathBuf> {
        let img = image::open(image_path)
            .context("Failed to open image for thumbnail generation")?;

        // Calculate thumbnail dimensions while maintaining aspect ratio
        let (width, height) = img.dimensions();
        let (thumb_width, thumb_height) = if width > height {
            let ratio = max_size as f32 / width as f32;
            (max_size, (height as f32 * ratio) as u32)
        } else {
            let ratio = max_size as f32 / height as f32;
            ((width as f32 * ratio) as u32, max_size)
        };

        // Resize image
        let thumbnail = img.resize(thumb_width, thumb_height, FilterType::Lanczos3);

        // Generate thumbnail filename based on original
        let original_stem = image_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");

        let thumb_filename = format!("thumb_{}_{}.jpg", original_stem, max_size);
        let thumb_path = self.thumbnail_path.join(&thumb_filename);

        // Save thumbnail as JPEG
        thumbnail
            .save(&thumb_path)
            .context("Failed to save thumbnail")?;

        Ok(thumb_path)
    }

    /// Delete a file and its thumbnail
    pub fn delete_file(&self, file_path: &Path, thumbnail_path: Option<&Path>) -> Result<()> {
        // Delete main file
        if file_path.exists() {
            std::fs::remove_file(file_path)
                .context("Failed to delete file")?;
        }

        // Delete thumbnail if exists
        if let Some(thumb_path) = thumbnail_path {
            if thumb_path.exists() {
                std::fs::remove_file(thumb_path)
                    .context("Failed to delete thumbnail")?;
            }
        }

        Ok(())
    }

    /// Get the full path for a relative path
    pub fn get_full_path(&self, relative_path: &str) -> PathBuf {
        self.base_path.join(relative_path)
    }

    /// Get thumbnail path
    pub fn get_thumbnail_path(&self) -> &Path {
        &self.thumbnail_path
    }

    /// Check if file exists
    pub fn file_exists(&self, relative_path: &str) -> bool {
        self.get_full_path(relative_path).exists()
    }

    /// Get file size
    pub fn get_file_size(&self, relative_path: &str) -> Result<u64> {
        let path = self.get_full_path(relative_path);
        let metadata = std::fs::metadata(path)?;
        Ok(metadata.len())
    }

    /// Detect media type from file extension
    pub fn detect_media_type(filename: &str) -> crate::models::MediaType {
        let extension = Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match extension.as_str() {
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "heif" => {
                crate::models::MediaType::Image
            }
            "mp4" | "mov" | "avi" | "mkv" | "webm" | "flv" | "wmv" | "m4v" => {
                crate::models::MediaType::Video
            }
            _ => crate::models::MediaType::Image, // Default to image
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_media_type() {
        assert_eq!(
            StorageManager::detect_media_type("photo.jpg"),
            crate::models::MediaType::Image
        );
        assert_eq!(
            StorageManager::detect_media_type("video.mp4"),
            crate::models::MediaType::Video
        );
    }
}
