use crate::models::{MediaItem, MediaType, Tag};
use anyhow::Result;
use rusqlite::{params, Connection};

// ========== Media Item Operations ==========

pub fn insert_media_item(conn: &Connection, item: &MediaItem) -> Result<i64> {
    conn.execute(
        "INSERT INTO media_items (
            filename, file_path, media_type, file_size, created_at, imported_at,
            latitude, longitude, exif_data, thumbnail_path, width, height, duration
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            item.filename,
            item.file_path,
            item.media_type.as_str(),
            item.file_size,
            item.created_at,
            item.imported_at,
            item.latitude,
            item.longitude,
            item.exif_data,
            item.thumbnail_path,
            item.width,
            item.height,
            item.duration,
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

pub fn get_media_item_by_id(conn: &Connection, id: i64) -> Result<Option<MediaItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                latitude, longitude, exif_data, thumbnail_path, width, height, duration
         FROM media_items WHERE id = ?1",
    )?;

    let result = stmt.query_row([id], |row| {
        Ok(MediaItem {
            id: Some(row.get(0)?),
            filename: row.get(1)?,
            file_path: row.get(2)?,
            media_type: MediaType::from_str(&row.get::<_, String>(3)?).unwrap(),
            file_size: row.get(4)?,
            created_at: row.get(5)?,
            imported_at: row.get(6)?,
            latitude: row.get(7)?,
            longitude: row.get(8)?,
            exif_data: row.get(9)?,
            thumbnail_path: row.get(10)?,
            width: row.get(11)?,
            height: row.get(12)?,
            duration: row.get(13)?,
        })
    });

    match result {
        Ok(item) => Ok(Some(item)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_all_media_items(conn: &Connection, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<MediaItem>> {
    let query = if let (Some(l), Some(o)) = (limit, offset) {
        format!(
            "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                    latitude, longitude, exif_data, thumbnail_path, width, height, duration
             FROM media_items ORDER BY created_at DESC LIMIT {} OFFSET {}",
            l, o
        )
    } else {
        "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                latitude, longitude, exif_data, thumbnail_path, width, height, duration
         FROM media_items ORDER BY created_at DESC".to_string()
    };

    let mut stmt = conn.prepare(&query)?;
    let items = stmt
        .query_map([], |row| {
            Ok(MediaItem {
                id: Some(row.get(0)?),
                filename: row.get(1)?,
                file_path: row.get(2)?,
                media_type: MediaType::from_str(&row.get::<_, String>(3)?).unwrap(),
                file_size: row.get(4)?,
                created_at: row.get(5)?,
                imported_at: row.get(6)?,
                latitude: row.get(7)?,
                longitude: row.get(8)?,
                exif_data: row.get(9)?,
                thumbnail_path: row.get(10)?,
                width: row.get(11)?,
                height: row.get(12)?,
                duration: row.get(13)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

pub fn search_media_by_date_range(
    conn: &Connection,
    start_date: i64,
    end_date: i64,
) -> Result<Vec<MediaItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                latitude, longitude, exif_data, thumbnail_path, width, height, duration
         FROM media_items
         WHERE created_at >= ?1 AND created_at <= ?2
         ORDER BY created_at DESC",
    )?;

    let items = stmt
        .query_map(params![start_date, end_date], |row| {
            Ok(MediaItem {
                id: Some(row.get(0)?),
                filename: row.get(1)?,
                file_path: row.get(2)?,
                media_type: MediaType::from_str(&row.get::<_, String>(3)?).unwrap(),
                file_size: row.get(4)?,
                created_at: row.get(5)?,
                imported_at: row.get(6)?,
                latitude: row.get(7)?,
                longitude: row.get(8)?,
                exif_data: row.get(9)?,
                thumbnail_path: row.get(10)?,
                width: row.get(11)?,
                height: row.get(12)?,
                duration: row.get(13)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

pub fn update_media_item(conn: &Connection, item: &MediaItem) -> Result<()> {
    if item.id.is_none() {
        return Err(anyhow::anyhow!("Cannot update media item without ID"));
    }

    conn.execute(
        "UPDATE media_items SET
            filename = ?1, file_path = ?2, media_type = ?3, file_size = ?4,
            created_at = ?5, imported_at = ?6, latitude = ?7, longitude = ?8,
            exif_data = ?9, thumbnail_path = ?10, width = ?11, height = ?12, duration = ?13
         WHERE id = ?14",
        params![
            item.filename,
            item.file_path,
            item.media_type.as_str(),
            item.file_size,
            item.created_at,
            item.imported_at,
            item.latitude,
            item.longitude,
            item.exif_data,
            item.thumbnail_path,
            item.width,
            item.height,
            item.duration,
            item.id,
        ],
    )?;

    Ok(())
}

pub fn delete_media_item(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM media_items WHERE id = ?1", [id])?;
    Ok(())
}

// ========== Tag Operations ==========

pub fn insert_tag(conn: &Connection, tag: &Tag) -> Result<i64> {
    conn.execute(
        "INSERT INTO tags (name, created_at) VALUES (?1, ?2)",
        params![tag.name, tag.created_at],
    )?;

    Ok(conn.last_insert_rowid())
}

pub fn get_tag_by_id(conn: &Connection, id: i64) -> Result<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, created_at FROM tags WHERE id = ?1")?;

    let result = stmt.query_row([id], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            created_at: row.get(2)?,
        })
    });

    match result {
        Ok(tag) => Ok(Some(tag)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_tag_by_name(conn: &Connection, name: &str) -> Result<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, created_at FROM tags WHERE name = ?1")?;

    let result = stmt.query_row([name], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            created_at: row.get(2)?,
        })
    });

    match result {
        Ok(tag) => Ok(Some(tag)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_all_tags(conn: &Connection) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, created_at FROM tags ORDER BY name ASC")?;

    let tags = stmt
        .query_map([], |row| {
            Ok(Tag {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(tags)
}

pub fn delete_tag(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM tags WHERE id = ?1", [id])?;
    Ok(())
}

// ========== Media-Tag Association Operations ==========

pub fn add_tag_to_media(conn: &Connection, media_id: i64, tag_id: i64) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO media_tags (media_id, tag_id) VALUES (?1, ?2)",
        params![media_id, tag_id],
    )?;
    Ok(())
}

pub fn remove_tag_from_media(conn: &Connection, media_id: i64, tag_id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM media_tags WHERE media_id = ?1 AND tag_id = ?2",
        params![media_id, tag_id],
    )?;
    Ok(())
}

pub fn get_tags_for_media(conn: &Connection, media_id: i64) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.created_at
         FROM tags t
         INNER JOIN media_tags mt ON t.id = mt.tag_id
         WHERE mt.media_id = ?1
         ORDER BY t.name ASC",
    )?;

    let tags = stmt
        .query_map([media_id], |row| {
            Ok(Tag {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(tags)
}

pub fn get_media_by_tags(conn: &Connection, tag_ids: &[i64]) -> Result<Vec<MediaItem>> {
    if tag_ids.is_empty() {
        return Ok(vec![]);
    }

    let placeholders = tag_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let query = format!(
        "SELECT DISTINCT m.id, m.filename, m.file_path, m.media_type, m.file_size,
                m.created_at, m.imported_at, m.latitude, m.longitude, m.exif_data,
                m.thumbnail_path, m.width, m.height, m.duration
         FROM media_items m
         INNER JOIN media_tags mt ON m.id = mt.media_id
         WHERE mt.tag_id IN ({})
         ORDER BY m.created_at DESC",
        placeholders
    );

    let mut stmt = conn.prepare(&query)?;
    let items = stmt
        .query_map(rusqlite::params_from_iter(tag_ids), |row| {
            Ok(MediaItem {
                id: Some(row.get(0)?),
                filename: row.get(1)?,
                file_path: row.get(2)?,
                media_type: MediaType::from_str(&row.get::<_, String>(3)?).unwrap(),
                file_size: row.get(4)?,
                created_at: row.get(5)?,
                imported_at: row.get(6)?,
                latitude: row.get(7)?,
                longitude: row.get(8)?,
                exif_data: row.get(9)?,
                thumbnail_path: row.get(10)?,
                width: row.get(11)?,
                height: row.get(12)?,
                duration: row.get(13)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}
