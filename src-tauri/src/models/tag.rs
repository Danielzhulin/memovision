use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: Option<i64>,
    pub name: String,
    pub created_at: i64, // Unix timestamp
    pub user_id: i64,    // Foreign key to users table
}

impl Tag {
    pub fn new(name: String, user_id: i64) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id: None,
            name,
            created_at: now,
            user_id,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaTag {
    pub media_id: i64,
    pub tag_id: i64,
}
