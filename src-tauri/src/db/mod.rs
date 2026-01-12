pub mod schema;
pub mod queries;

use anyhow::Result;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use std::path::PathBuf;

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(db_path: Option<PathBuf>) -> Result<Self> {
        // Use provided path or default to ./data/memovision.db
        let path = db_path.unwrap_or_else(|| PathBuf::from("./data/memovision.db"));

        // Create parent directory if it doesn't exist
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&path)?;

        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON", [])?;

        // Initialize schema
        schema::initialize_database(&conn)?;

        tracing::info!("Database initialized at: {}", path.display());

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn get_connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.conn)
    }
}

// Make Database clonable so it can be shared across API handlers
impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            conn: Arc::clone(&self.conn),
        }
    }
}
