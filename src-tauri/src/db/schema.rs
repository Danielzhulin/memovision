use rusqlite::Connection;
use anyhow::Result;

pub const SCHEMA_VERSION: i32 = 1;

pub fn initialize_database(conn: &Connection) -> Result<()> {
    // Create schema version table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL
        )",
        [],
    )?;

    // Check current schema version
    let current_version: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    // Apply migrations if needed
    if current_version < SCHEMA_VERSION {
        apply_migrations(conn, current_version)?;
    }

    Ok(())
}

fn apply_migrations(conn: &Connection, from_version: i32) -> Result<()> {
    let now = chrono::Utc::now().timestamp();

    if from_version < 1 {
        // Migration 1: Initial schema
        create_initial_schema(conn)?;

        conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
            [1, now],
        )?;
    }

    Ok(())
}

fn create_initial_schema(conn: &Connection) -> Result<()> {
    // Create media_items table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS media_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            filename TEXT NOT NULL,
            file_path TEXT NOT NULL UNIQUE,
            media_type TEXT NOT NULL CHECK(media_type IN ('image', 'video')),
            file_size INTEGER NOT NULL,
            created_at INTEGER NOT NULL,
            imported_at INTEGER NOT NULL,
            latitude REAL,
            longitude REAL,
            exif_data TEXT,
            thumbnail_path TEXT,
            width INTEGER,
            height INTEGER,
            duration INTEGER
        )",
        [],
    )?;

    // Create indexes for media_items
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_created_at ON media_items(created_at)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_media_type ON media_items(media_type)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_location ON media_items(latitude, longitude)",
        [],
    )?;

    // Create tags table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tags (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            created_at INTEGER NOT NULL
        )",
        [],
    )?;

    // Create media_tags junction table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS media_tags (
            media_id INTEGER NOT NULL,
            tag_id INTEGER NOT NULL,
            PRIMARY KEY (media_id, tag_id),
            FOREIGN KEY (media_id) REFERENCES media_items(id) ON DELETE CASCADE,
            FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
        )",
        [],
    )?;

    // Create indexes for media_tags
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_media_tags_media ON media_tags(media_id)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_media_tags_tag ON media_tags(tag_id)",
        [],
    )?;

    Ok(())
}
