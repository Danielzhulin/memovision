use anyhow::{Context, Result};
use chrono::{DateTime, NaiveDateTime, Utc};
use exif::{In, Reader, Tag};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Extracted EXIF metadata from an image
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifData {
    /// GPS latitude in decimal degrees (positive = North, negative = South)
    pub latitude: Option<f64>,
    /// GPS longitude in decimal degrees (positive = East, negative = West)
    pub longitude: Option<f64>,
    /// Camera make (e.g., "Canon", "Nikon")
    pub camera_make: Option<String>,
    /// Camera model (e.g., "Canon EOS 5D Mark IV")
    pub camera_model: Option<String>,
    /// Original capture date/time (when photo was taken)
    pub date_taken: Option<DateTime<Utc>>,
    /// Image width in pixels
    pub width: Option<u32>,
    /// Image height in pixels
    pub height: Option<u32>,
    /// ISO speed rating
    pub iso: Option<u32>,
    /// Exposure time in seconds
    pub exposure_time: Option<String>,
    /// F-number (aperture)
    pub f_number: Option<String>,
    /// Focal length in mm
    pub focal_length: Option<String>,
}

impl ExifData {
    /// Create empty EXIF data (all fields None)
    pub fn empty() -> Self {
        Self {
            latitude: None,
            longitude: None,
            camera_make: None,
            camera_model: None,
            date_taken: None,
            width: None,
            height: None,
            iso: None,
            exposure_time: None,
            f_number: None,
            focal_length: None,
        }
    }

    /// Serialize to JSON string for database storage
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string(self).context("Failed to serialize EXIF data to JSON")
    }
}

/// Extract EXIF data from an image file
pub fn extract_exif(image_path: &Path) -> Result<ExifData> {
    let file = File::open(image_path)
        .context(format!("Failed to open image file: {}", image_path.display()))?;
    let mut bufreader = BufReader::new(file);

    // Try to read EXIF data
    let exifreader = match Reader::new().read_from_container(&mut bufreader) {
        Ok(reader) => reader,
        Err(e) => {
            // If EXIF reading fails, return empty data (not all images have EXIF)
            tracing::debug!("No EXIF data found in {}: {}", image_path.display(), e);
            return Ok(ExifData::empty());
        }
    };

    let mut exif_data = ExifData::empty();

    // Extract GPS coordinates
    if let (Some(lat), Some(lat_ref), Some(lon), Some(lon_ref)) = (
        exifreader.get_field(Tag::GPSLatitude, In::PRIMARY),
        exifreader.get_field(Tag::GPSLatitudeRef, In::PRIMARY),
        exifreader.get_field(Tag::GPSLongitude, In::PRIMARY),
        exifreader.get_field(Tag::GPSLongitudeRef, In::PRIMARY),
    ) {
        exif_data.latitude = parse_gps_coordinate(&lat.display_value().to_string());
        exif_data.longitude = parse_gps_coordinate(&lon.display_value().to_string());

        // Apply hemisphere (N/S for latitude, E/W for longitude)
        if let Some(lat_ref_val) = lat_ref.display_value().to_string().chars().next() {
            if lat_ref_val == 'S' {
                exif_data.latitude = exif_data.latitude.map(|v| -v);
            }
        }
        if let Some(lon_ref_val) = lon_ref.display_value().to_string().chars().next() {
            if lon_ref_val == 'W' {
                exif_data.longitude = exif_data.longitude.map(|v| -v);
            }
        }
    }

    // Extract camera make and model
    if let Some(field) = exifreader.get_field(Tag::Make, In::PRIMARY) {
        exif_data.camera_make = Some(field.display_value().to_string().trim().to_string());
    }
    if let Some(field) = exifreader.get_field(Tag::Model, In::PRIMARY) {
        exif_data.camera_model = Some(field.display_value().to_string().trim().to_string());
    }

    // Extract original date/time
    if let Some(field) = exifreader.get_field(Tag::DateTimeOriginal, In::PRIMARY) {
        let datetime_str = field.display_value().to_string();
        exif_data.date_taken = parse_exif_datetime(&datetime_str);
    }

    // Extract image dimensions
    if let Some(field) = exifreader.get_field(Tag::PixelXDimension, In::PRIMARY) {
        exif_data.width = field.value.get_uint(0).map(|v| v as u32);
    }
    if let Some(field) = exifreader.get_field(Tag::PixelYDimension, In::PRIMARY) {
        exif_data.height = field.value.get_uint(0).map(|v| v as u32);
    }

    // Fallback to ExifImageWidth/Height if PixelXDimension/YDimension not available
    if exif_data.width.is_none() {
        if let Some(field) = exifreader.get_field(Tag::ImageWidth, In::PRIMARY) {
            exif_data.width = field.value.get_uint(0).map(|v| v as u32);
        }
    }
    if exif_data.height.is_none() {
        if let Some(field) = exifreader.get_field(Tag::ImageLength, In::PRIMARY) {
            exif_data.height = field.value.get_uint(0).map(|v| v as u32);
        }
    }

    // Extract ISO
    if let Some(field) = exifreader.get_field(Tag::PhotographicSensitivity, In::PRIMARY) {
        exif_data.iso = field.value.get_uint(0).map(|v| v as u32);
    }

    // Extract exposure time
    if let Some(field) = exifreader.get_field(Tag::ExposureTime, In::PRIMARY) {
        exif_data.exposure_time = Some(field.display_value().to_string());
    }

    // Extract f-number
    if let Some(field) = exifreader.get_field(Tag::FNumber, In::PRIMARY) {
        exif_data.f_number = Some(field.display_value().to_string());
    }

    // Extract focal length
    if let Some(field) = exifreader.get_field(Tag::FocalLength, In::PRIMARY) {
        exif_data.focal_length = Some(field.display_value().to_string());
    }

    Ok(exif_data)
}

/// Parse GPS coordinate from EXIF format (degrees, minutes, seconds)
/// Input format: "degrees minutes seconds" or similar variations
fn parse_gps_coordinate(coord_str: &str) -> Option<f64> {
    // EXIF GPS format: "deg min sec" as rational numbers
    // Example: "37 deg 46 min 30.12 sec"
    let parts: Vec<&str> = coord_str.split_whitespace().collect();

    if parts.len() < 6 {
        return None;
    }

    let degrees: f64 = parts[0].parse().ok()?;
    let minutes: f64 = parts[2].parse().ok()?;
    let seconds: f64 = parts[4].parse().ok()?;

    // Convert to decimal degrees: degrees + minutes/60 + seconds/3600
    Some(degrees + minutes / 60.0 + seconds / 3600.0)
}

/// Parse EXIF datetime string to UTC DateTime
/// EXIF format: "YYYY:MM:DD HH:MM:SS"
fn parse_exif_datetime(datetime_str: &str) -> Option<DateTime<Utc>> {
    // Replace colons in date part with dashes for standard format
    let normalized = datetime_str.replacen(':', "-", 2);

    // Try parsing with format "YYYY-MM-DD HH:MM:SS"
    if let Ok(naive_dt) = NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%d %H:%M:%S") {
        return Some(DateTime::from_naive_utc_and_offset(naive_dt, Utc));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Datelike, Timelike};

    #[test]
    fn test_parse_gps_coordinate() {
        // Test parsing GPS coordinate
        let coord = parse_gps_coordinate("37 deg 46 min 30.12 sec");
        assert!(coord.is_some());
        if let Some(c) = coord {
            // 37 + 46/60 + 30.12/3600 ≈ 37.775033
            assert!((c - 37.775033).abs() < 0.0001);
        }
    }

    #[test]
    fn test_parse_exif_datetime() {
        let dt = parse_exif_datetime("2024:01:15 14:30:45");
        assert!(dt.is_some());
        if let Some(d) = dt {
            assert_eq!(d.year(), 2024);
            assert_eq!(d.month(), 1);
            assert_eq!(d.day(), 15);
            assert_eq!(d.hour(), 14);
            assert_eq!(d.minute(), 30);
            assert_eq!(d.second(), 45);
        }
    }

    #[test]
    fn test_empty_exif_data() {
        let exif = ExifData::empty();
        assert!(exif.latitude.is_none());
        assert!(exif.longitude.is_none());
        assert!(exif.camera_make.is_none());
    }
}
