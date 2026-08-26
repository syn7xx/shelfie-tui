use base64::Engine as _;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::db::models::{BookDetails, CdDetails, GameDetails, LibraryItem, MovieDetails, UserItem};
use crate::error::AppError;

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

/// Export the entire library to a JSON backup file. Returns the number of items exported.
pub async fn export_json(pool: &SqlitePool, path: &str) -> Result<usize, AppError> {
    let items = read_all_items(pool).await?;
    let count = items.len();
    let backup = Backup {
        version: BACKUP_VERSION,
        exported_at: time::OffsetDateTime::now_utc().to_string(),
        items,
    };
    let raw = serde_json::to_string_pretty(&backup).map_err(|e| AppError::Parse(e.to_string()))?;
    atomic_write(path, &raw)?;
    Ok(count)
}

async fn read_all_items(pool: &SqlitePool) -> Result<Vec<BackupItem>, AppError> {
    let rows = sqlx::query_as::<_, LibraryItem>("SELECT * FROM library_items ORDER BY title")
        .fetch_all(pool)
        .await?;

    let mut items = Vec::with_capacity(rows.len());
    for item in rows {
        let user = sqlx::query_as::<_, UserItem>("SELECT * FROM user_item WHERE item_id = ?1")
            .bind(&item.id)
            .fetch_optional(pool)
            .await?;
        let cover = sqlx::query_scalar::<_, Vec<u8>>("SELECT data FROM covers WHERE item_id = ?1")
            .bind(&item.id)
            .fetch_optional(pool)
            .await?;
        let details = read_details(pool, &item).await?;

        items.push(BackupItem {
            id: item.id,
            item_type: item.item_type,
            title: item.title,
            original_title: item.original_title,
            year: item.year,
            description: item.description,
            created_at: item.created_at,
            updated_at: item.updated_at,
            user,
            details,
            cover_base64: cover
                .map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes)),
        });
    }
    Ok(items)
}

async fn read_details(pool: &SqlitePool, item: &LibraryItem) -> Result<Details, AppError> {
    match item.item_type.as_str() {
        "movie" => {
            let d =
                sqlx::query_as::<_, MovieDetails>("SELECT * FROM movie_details WHERE item_id = ?1")
                    .bind(&item.id)
                    .fetch_optional(pool)
                    .await?;
            Ok(Details::Movie(d.unwrap_or_else(|| MovieDetails {
                item_id: item.id.clone(),
                runtime_min: None,
                countries: None,
                genres: None,
                edition_type: None,
                director: None,
            })))
        }
        "cd" => {
            let d = sqlx::query_as::<_, CdDetails>("SELECT * FROM cd_details WHERE item_id = ?1")
                .bind(&item.id)
                .fetch_optional(pool)
                .await?;
            Ok(Details::Cd(d.unwrap_or_else(|| CdDetails {
                item_id: item.id.clone(),
                artist: None,
                album_type: None,
                label: None,
                catalog_number: None,
                cd_format: None,
                disc_count: None,
                genres: None,
                countries: None,
                deezer_id: None,
                rating: None,
                comment: None,
            })))
        }
        "game" => {
            let d =
                sqlx::query_as::<_, GameDetails>("SELECT * FROM game_details WHERE item_id = ?1")
                    .bind(&item.id)
                    .fetch_optional(pool)
                    .await?;
            Ok(Details::Game(d.unwrap_or_else(|| GameDetails {
                item_id: item.id.clone(),
                platform: None,
                developer: None,
                publisher: None,
                genres: None,
                modes: None,
                cover_url: None,
            })))
        }
        "book" => {
            let d =
                sqlx::query_as::<_, BookDetails>("SELECT * FROM book_details WHERE item_id = ?1")
                    .bind(&item.id)
                    .fetch_optional(pool)
                    .await?;
            Ok(Details::Book(d.unwrap_or_else(|| BookDetails {
                item_id: item.id.clone(),
                author: None,
                pages: None,
                publisher: None,
                isbn: None,
                genres: None,
            })))
        }
        other => Err(AppError::Other(format!("unknown item_type: {other}"))),
    }
}

fn atomic_write(path: &str, contents: &str) -> Result<(), AppError> {
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, contents).map_err(AppError::Io)?;
    std::fs::rename(&tmp, path).map_err(AppError::Io)?;
    Ok(())
}
