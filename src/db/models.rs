use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ---- Core tables ----

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct LibraryItem {
    pub id: String,
    pub item_type: String,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct UserItem {
    pub item_id: String,
    pub status: String,
    pub rating: Option<i32>,
    pub comment: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}

// ---- Type-specific details ----

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct MovieDetails {
    pub item_id: String,
    pub runtime_min: Option<i32>,
    pub countries: Option<String>,
    pub genres: Option<String>,
    pub edition_type: Option<String>,
    pub director: Option<String>,
    pub cover_path: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct CdDetails {
    pub item_id: String,
    pub artist: Option<String>,
    pub album_type: Option<String>,
    pub label: Option<String>,
    pub catalog_number: Option<String>,
    pub cd_format: Option<String>,
    pub disc_count: Option<i32>,
    pub genres: Option<String>,
    pub countries: Option<String>,
    pub deezer_id: Option<i64>,
    pub rating: Option<i32>,
    pub comment: Option<String>,
    pub cover_path: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct GameDetails {
    pub item_id: String,
    pub platform: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub genres: Option<String>,
    pub modes: Option<String>,
    pub cover_url: Option<String>,
    pub cover_path: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct BookDetails {
    pub item_id: String,
    pub author: Option<String>,
    pub pages: Option<i32>,
    pub publisher: Option<String>,
    pub isbn: Option<String>,
    pub genres: Option<String>,
    pub cover_path: Option<String>,
}
