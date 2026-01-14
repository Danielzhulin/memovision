use crate::models::{MediaItem, MediaType, Tag, User};
use anyhow::Result;
use rusqlite::{params, Connection};

// ========== User Operations ==========

pub fn insert_user(conn: &Connection, user: &User) -> Result<i64> {
    conn.execute(
        "INSERT INTO users (username, email, password_hash, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            user.username,
            user.email,
            user.password_hash,
            user.created_at,
            user.updated_at,
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

pub fn get_user_by_id(conn: &Connection, id: i64) -> Result<Option<User>> {
    let mut stmt = conn.prepare(
        "SELECT id, username, email, password_hash, created_at, updated_at
         FROM users WHERE id = ?1",
    )?;

    let result = stmt.query_row([id], |row| {
        Ok(User {
            id: Some(row.get(0)?),
            username: row.get(1)?,
            email: row.get(2)?,
            password_hash: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    });

    match result {
        Ok(user) => Ok(Some(user)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_user_by_username(conn: &Connection, username: &str) -> Result<Option<User>> {
    let mut stmt = conn.prepare(
        "SELECT id, username, email, password_hash, created_at, updated_at
         FROM users WHERE username = ?1",
    )?;

    let result = stmt.query_row([username], |row| {
        Ok(User {
            id: Some(row.get(0)?),
            username: row.get(1)?,
            email: row.get(2)?,
            password_hash: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    });

    match result {
        Ok(user) => Ok(Some(user)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_user_by_email(conn: &Connection, email: &str) -> Result<Option<User>> {
    let mut stmt = conn.prepare(
        "SELECT id, username, email, password_hash, created_at, updated_at
         FROM users WHERE email = ?1",
    )?;

    let result = stmt.query_row([email], |row| {
        Ok(User {
            id: Some(row.get(0)?),
            username: row.get(1)?,
            email: row.get(2)?,
            password_hash: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    });

    match result {
        Ok(user) => Ok(Some(user)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_user_by_username_or_email(conn: &Connection, identifier: &str) -> Result<Option<User>> {
    let mut stmt = conn.prepare(
        "SELECT id, username, email, password_hash, created_at, updated_at
         FROM users WHERE username = ?1 OR email = ?1",
    )?;

    let result = stmt.query_row([identifier], |row| {
        Ok(User {
            id: Some(row.get(0)?),
            username: row.get(1)?,
            email: row.get(2)?,
            password_hash: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    });

    match result {
        Ok(user) => Ok(Some(user)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

// ========== Media Item Operations ==========

pub fn insert_media_item(conn: &Connection, item: &MediaItem) -> Result<i64> {
    conn.execute(
        "INSERT INTO media_items (
            filename, file_path, media_type, file_size, created_at, imported_at,
            latitude, longitude, exif_data, thumbnail_path, width, height, duration, user_id
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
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
            item.user_id,
        ],
    )?;

    Ok(conn.last_insert_rowid())
}

pub fn get_media_item_by_id(conn: &Connection, id: i64, user_id: i64) -> Result<Option<MediaItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                latitude, longitude, exif_data, thumbnail_path, width, height, duration, user_id
         FROM media_items WHERE id = ?1 AND user_id = ?2",
    )?;

    let result = stmt.query_row(params![id, user_id], |row| {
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
            user_id: row.get(14)?,
        })
    });

    match result {
        Ok(item) => Ok(Some(item)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_all_media_items(conn: &Connection, user_id: i64, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<MediaItem>> {
    let query = if let (Some(l), Some(o)) = (limit, offset) {
        format!(
            "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                    latitude, longitude, exif_data, thumbnail_path, width, height, duration, user_id
             FROM media_items WHERE user_id = {} ORDER BY created_at DESC LIMIT {} OFFSET {}",
            user_id, l, o
        )
    } else {
        format!(
            "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                    latitude, longitude, exif_data, thumbnail_path, width, height, duration, user_id
             FROM media_items WHERE user_id = {} ORDER BY created_at DESC",
            user_id
        )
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
                user_id: row.get(14)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

pub fn search_media_by_date_range(
    conn: &Connection,
    user_id: i64,
    start_date: i64,
    end_date: i64,
) -> Result<Vec<MediaItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, filename, file_path, media_type, file_size, created_at, imported_at,
                latitude, longitude, exif_data, thumbnail_path, width, height, duration, user_id
         FROM media_items
         WHERE user_id = ?1 AND created_at >= ?2 AND created_at <= ?3
         ORDER BY created_at DESC",
    )?;

    let items = stmt
        .query_map(params![user_id, start_date, end_date], |row| {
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
                user_id: row.get(14)?,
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

pub fn delete_media_item(conn: &Connection, id: i64, user_id: i64) -> Result<()> {
    conn.execute("DELETE FROM media_items WHERE id = ?1 AND user_id = ?2", params![id, user_id])?;
    Ok(())
}

// ========== Tag Operations ==========

pub fn insert_tag(conn: &Connection, tag: &Tag) -> Result<i64> {
    conn.execute(
        "INSERT INTO tags (name, created_at, user_id) VALUES (?1, ?2, ?3)",
        params![tag.name, tag.created_at, tag.user_id],
    )?;

    Ok(conn.last_insert_rowid())
}

pub fn get_tag_by_id(conn: &Connection, id: i64, user_id: i64) -> Result<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, created_at, user_id FROM tags WHERE id = ?1 AND user_id = ?2")?;

    let result = stmt.query_row(params![id, user_id], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            created_at: row.get(2)?,
            user_id: row.get(3)?,
        })
    });

    match result {
        Ok(tag) => Ok(Some(tag)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_tag_by_name(conn: &Connection, name: &str, user_id: i64) -> Result<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, created_at, user_id FROM tags WHERE name = ?1 AND user_id = ?2")?;

    let result = stmt.query_row(params![name, user_id], |row| {
        Ok(Tag {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            created_at: row.get(2)?,
            user_id: row.get(3)?,
        })
    });

    match result {
        Ok(tag) => Ok(Some(tag)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn get_all_tags(conn: &Connection, user_id: i64) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, created_at, user_id FROM tags WHERE user_id = ?1 ORDER BY name ASC")?;

    let tags = stmt
        .query_map([user_id], |row| {
            Ok(Tag {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                created_at: row.get(2)?,
                user_id: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(tags)
}

pub fn delete_tag(conn: &Connection, id: i64, user_id: i64) -> Result<()> {
    conn.execute("DELETE FROM tags WHERE id = ?1 AND user_id = ?2", params![id, user_id])?;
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

pub fn get_tags_for_media(conn: &Connection, media_id: i64, user_id: i64) -> Result<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.created_at, t.user_id
         FROM tags t
         INNER JOIN media_tags mt ON t.id = mt.tag_id
         WHERE mt.media_id = ?1 AND t.user_id = ?2
         ORDER BY t.name ASC",
    )?;

    let tags = stmt
        .query_map(params![media_id, user_id], |row| {
            Ok(Tag {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                created_at: row.get(2)?,
                user_id: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(tags)
}

pub fn get_media_by_tags(conn: &Connection, tag_ids: &[i64], user_id: i64) -> Result<Vec<MediaItem>> {
    if tag_ids.is_empty() {
        return Ok(vec![]);
    }

    let placeholders = tag_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let query = format!(
        "SELECT DISTINCT m.id, m.filename, m.file_path, m.media_type, m.file_size,
                m.created_at, m.imported_at, m.latitude, m.longitude, m.exif_data,
                m.thumbnail_path, m.width, m.height, m.duration, m.user_id
         FROM media_items m
         INNER JOIN media_tags mt ON m.id = mt.media_id
         WHERE mt.tag_id IN ({}) AND m.user_id = ?
         ORDER BY m.created_at DESC",
        placeholders
    );

    let mut stmt = conn.prepare(&query)?;

    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = tag_ids.iter()
        .map(|id| Box::new(*id) as Box<dyn rusqlite::ToSql>)
        .collect();
    params_vec.push(Box::new(user_id));

    let items = stmt
        .query_map(rusqlite::params_from_iter(params_vec.iter().map(|p| p.as_ref())), |row| {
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
                user_id: row.get(14)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}
