use serde::{Deserialize, Serialize};

use crate::db::models::{BookDetails, CdDetails, GameDetails, MovieDetails, UserItem};

pub const BACKUP_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
pub struct Backup {
    pub version: u32,
    pub exported_at: String,
    pub items: Vec<BackupItem>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupItem {
    pub id: String,
    pub item_type: String,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub user: Option<UserItem>,
    pub details: Details,
    pub cover_base64: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Details {
    Movie(MovieDetails),
    Cd(CdDetails),
    Game(GameDetails),
    Book(BookDetails),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    Replace,
    Merge,
}

#[derive(Debug)]
pub struct ImportSummary {
    pub imported: usize,
    pub skipped: usize,
}

/// Expand a leading `~/` to the current user's home directory.
pub fn resolve_path(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return format!("{}/{}", home.trim_end_matches('/'), rest);
        }
    }
    path.to_string()
}
