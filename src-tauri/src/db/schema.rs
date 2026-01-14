use rusqlite::Connection;
use anyhow::Result;

pub const SCHEMA_VERSION: i32 = 2;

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

    if from_version < 2 {
        // Migration 2: Add authentication
        add_authentication_schema(conn)?;

        conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
            [2, now],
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

fn add_authentication_schema(conn: &Connection) -> Result<()> {
    use crate::auth::hash_password;

    // Create users table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            email TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        )",
        [],
    )?;

    // Create indexes for users
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_users_username ON users(username)",
        [],
    )?;

    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_users_email ON users(email)",
        [],
    )?;

    // Check if there's existing data that needs a default user
    let media_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM media_items",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

    // Check if admin user already exists
    let admin_exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM users WHERE username = 'admin'",
        [],
        |row| row.get(0),
    ).unwrap_or(0);

    // If there's existing media and no admin user, create a default admin user
    if media_count > 0 && admin_exists == 0 {
        let now = chrono::Utc::now().timestamp();
        let admin_password = std::env::var("ADMIN_PASSWORD")
            .unwrap_or_else(|_| "changeme123".to_string());

        let password_hash = hash_password(&admin_password)
            .expect("Failed to hash admin password");

        conn.execute(
            "INSERT INTO users (username, email, password_hash, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            ["admin", "admin@memovision.local", &password_hash, &now.to_string(), &now.to_string()],
        )?;

        tracing::info!("Created default admin user for existing data");
        tracing::warn!("IMPORTANT: Change admin password immediately! Default password: {}", admin_password);
    }

    // Check if user_id column exists in media_items
    let media_has_user_id: bool = conn
        .prepare("SELECT user_id FROM media_items LIMIT 1")
        .is_ok();

    if !media_has_user_id {
        // Add user_id column to media_items
        // Note: SQLite's ALTER TABLE doesn't support adding foreign key constraints directly
        // The foreign key relationship is enforced at the application layer via our queries
        conn.execute(
            "ALTER TABLE media_items ADD COLUMN user_id INTEGER NOT NULL DEFAULT 1",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_media_items_user ON media_items(user_id)",
            [],
        )?;
    }

    // Check if user_id column exists in tags
    let tags_has_user_id: bool = conn
        .prepare("SELECT user_id FROM tags LIMIT 1")
        .is_ok();

    if !tags_has_user_id {
        // Add user_id column to tags
        conn.execute(
            "ALTER TABLE tags ADD COLUMN user_id INTEGER NOT NULL DEFAULT 1",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_tags_user ON tags(user_id)",
            [],
        )?;
    }

    Ok(())
}
