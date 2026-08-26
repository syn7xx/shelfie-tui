use std::collections::HashMap;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserItem>,
    pub details: Details,
    #[serde(skip_serializing_if = "Option::is_none")]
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
    let raw = serde_json::to_string_pretty(&backup)?;
    atomic_write(path, &raw)?;
    Ok(count)
}

async fn read_all_items(pool: &SqlitePool) -> Result<Vec<BackupItem>, AppError> {
    let rows = sqlx::query_as::<_, LibraryItem>("SELECT * FROM library_items ORDER BY title")
        .fetch_all(pool)
        .await?;

    // Bulk-load the per-item tables once instead of querying per item (N+1).
    let users: HashMap<String, UserItem> = sqlx::query_as::<_, UserItem>("SELECT * FROM user_item")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|u| (u.item_id.clone(), u))
        .collect();

    let covers: HashMap<String, Vec<u8>> =
        sqlx::query_as::<_, (String, Vec<u8>)>("SELECT item_id, data FROM covers")
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect();

    let movies: HashMap<String, MovieDetails> =
        sqlx::query_as::<_, MovieDetails>("SELECT * FROM movie_details")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|d| (d.item_id.clone(), d))
            .collect();
    let cds: HashMap<String, CdDetails> =
        sqlx::query_as::<_, CdDetails>("SELECT * FROM cd_details")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|d| (d.item_id.clone(), d))
            .collect();
    let games: HashMap<String, GameDetails> =
        sqlx::query_as::<_, GameDetails>("SELECT * FROM game_details")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|d| (d.item_id.clone(), d))
            .collect();
    let books: HashMap<String, BookDetails> =
        sqlx::query_as::<_, BookDetails>("SELECT * FROM book_details")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|d| (d.item_id.clone(), d))
            .collect();

    let mut items = Vec::with_capacity(rows.len());
    for item in rows {
        let user = users.get(&item.id).cloned();
        let cover = covers.get(&item.id).cloned();
        let details = match item.item_type.as_str() {
            "movie" => {
                Details::Movie(
                    movies
                        .get(&item.id)
                        .cloned()
                        .unwrap_or_else(|| MovieDetails {
                            item_id: item.id.clone(),
                            runtime_min: None,
                            countries: None,
                            genres: None,
                            edition_type: None,
                            director: None,
                        }),
                )
            }
            "cd" => Details::Cd(cds.get(&item.id).cloned().unwrap_or_else(|| CdDetails {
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
            })),
            "game" => Details::Game(games.get(&item.id).cloned().unwrap_or_else(|| GameDetails {
                item_id: item.id.clone(),
                platform: None,
                developer: None,
                publisher: None,
                genres: None,
                modes: None,
                cover_url: None,
            })),
            "book" => Details::Book(books.get(&item.id).cloned().unwrap_or_else(|| BookDetails {
                item_id: item.id.clone(),
                author: None,
                pages: None,
                publisher: None,
                isbn: None,
                genres: None,
            })),
            other => return Err(AppError::Other(format!("unknown item_type: {other}"))),
        };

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

fn atomic_write(path: &str, contents: &str) -> Result<(), AppError> {
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, contents).map_err(AppError::Io)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

/// Import a JSON backup. `mode` selects full restore (`Replace`) or safe union (`Merge`).
pub async fn import_json(
    pool: &SqlitePool,
    path: &str,
    mode: ImportMode,
) -> Result<ImportSummary, AppError> {
    let raw = std::fs::read_to_string(path).map_err(AppError::Io)?;
    let backup: Backup = serde_json::from_str(&raw)?;
    if backup.version != BACKUP_VERSION {
        return Err(AppError::Other(format!(
            "unsupported backup version {} (expected {})",
            backup.version, BACKUP_VERSION
        )));
    }

    let mut tx = pool.begin().await?;
    if mode == ImportMode::Replace {
        sqlx::query("DELETE FROM library_items")
            .execute(&mut *tx)
            .await?;
    }

    let mut imported = 0;
    let mut skipped = 0;
    for item in &backup.items {
        if mode == ImportMode::Merge {
            let existing: Option<String> =
                sqlx::query_scalar("SELECT id FROM library_items WHERE id = ?1")
                    .bind(&item.id)
                    .fetch_optional(&mut *tx)
                    .await?;
            if existing.is_some() {
                skipped += 1;
                continue;
            }
        }
        insert_item(&mut tx, item).await?;
        imported += 1;
    }
    tx.commit().await?;

    Ok(ImportSummary { imported, skipped })
}

async fn insert_item(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    item: &BackupItem,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO library_items \
         (id, item_type, title, original_title, year, description, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )
    .bind(&item.id)
    .bind(&item.item_type)
    .bind(&item.title)
    .bind(&item.original_title)
    .bind(item.year)
    .bind(&item.description)
    .bind(&item.created_at)
    .bind(&item.updated_at)
    .execute(&mut **tx)
    .await?;

    if let Some(user) = &item.user {
        sqlx::query(
            "INSERT INTO user_item \
             (item_id, status, rating, comment, started_at, finished_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .bind(&item.id)
        .bind(&user.status)
        .bind(user.rating)
        .bind(&user.comment)
        .bind(&user.started_at)
        .bind(&user.finished_at)
        .execute(&mut **tx)
        .await?;
    }

    match &item.details {
        Details::Movie(d) => {
            sqlx::query(
                "INSERT INTO movie_details \
                 (item_id, runtime_min, countries, genres, edition_type, director) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(&item.id)
            .bind(d.runtime_min)
            .bind(&d.countries)
            .bind(&d.genres)
            .bind(&d.edition_type)
            .bind(&d.director)
            .execute(&mut **tx)
            .await?;
        }
        Details::Cd(d) => {
            sqlx::query(
                "INSERT INTO cd_details \
                 (item_id, artist, album_type, label, catalog_number, cd_format, \
                  disc_count, genres, countries, deezer_id, rating, comment) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            )
            .bind(&item.id)
            .bind(&d.artist)
            .bind(&d.album_type)
            .bind(&d.label)
            .bind(&d.catalog_number)
            .bind(&d.cd_format)
            .bind(d.disc_count)
            .bind(&d.genres)
            .bind(&d.countries)
            .bind(d.deezer_id)
            .bind(d.rating)
            .bind(&d.comment)
            .execute(&mut **tx)
            .await?;
        }
        Details::Game(d) => {
            sqlx::query(
                "INSERT INTO game_details \
                 (item_id, platform, developer, publisher, genres, modes, cover_url) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )
            .bind(&item.id)
            .bind(&d.platform)
            .bind(&d.developer)
            .bind(&d.publisher)
            .bind(&d.genres)
            .bind(&d.modes)
            .bind(&d.cover_url)
            .execute(&mut **tx)
            .await?;
        }
        Details::Book(d) => {
            sqlx::query(
                "INSERT INTO book_details \
                 (item_id, author, pages, publisher, isbn, genres) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(&item.id)
            .bind(&d.author)
            .bind(d.pages)
            .bind(&d.publisher)
            .bind(&d.isbn)
            .bind(&d.genres)
            .execute(&mut **tx)
            .await?;
        }
    }

    if let Some(b64) = &item.cover_base64 {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|e| AppError::Parse(format!("invalid cover base64: {e}")))?;
        sqlx::query("INSERT INTO covers (item_id, data) VALUES (?1, ?2)")
            .bind(&item.id)
            .bind(&bytes)
            .execute(&mut **tx)
            .await?;
    }

    Ok(())
}
