pub mod books;
pub mod cds;
pub mod games;
pub mod movies;

use crate::error::AppError;
use crate::provider;
use crate::tui::state::{AddResult, EDITIONS, ItemType, PLATFORMS};

/// Error produced while saving a provider search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// The item already exists in the library.
    Duplicate {
        title: String,
        /// Platform the duplicate was detected on (games only).
        platform: Option<String>,
    },
}

/// Download cover image and save to disk, then update DB cover_path.
pub fn download_cover_and_save(
    data_dir: &str,
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    cover_url: &str,
    item_id: &str,
    item_type: ItemType,
) {
    let client = match reqwest::blocking::Client::builder()
        .user_agent("shelfie-tui/0.1")
        .build()
    {
        Ok(c) => c,
        Err(_) => return,
    };
    let response = match client.get(cover_url).send() {
        Ok(r) => r,
        Err(_) => return,
    };
    let ext = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .and_then(|ct| match ct {
            s if s.contains("image/jpeg") => Some("jpg"),
            s if s.contains("image/png") => Some("png"),
            s if s.contains("image/webp") => Some("webp"),
            _ => None,
        })
        .unwrap_or("jpg");
    let bytes = match response.bytes() {
        Ok(b) => b,
        Err(_) => return,
    };
    let path = format!(
        "{}/covers/{}/{}.{}",
        data_dir,
        item_type.as_str(),
        item_id,
        ext
    );
    if std::fs::write(&path, &bytes).is_err() {
        return;
    }
    let db = db.clone();
    let id = item_id.to_string();
    let p = path.clone();
    let table = if item_type == ItemType::Cd {
        "cd_details"
    } else if item_type == ItemType::Game {
        "game_details"
    } else if item_type == ItemType::Book {
        "book_details"
    } else {
        "movie_details"
    };
    let _ = rt.block_on(async move {
        let query = format!("UPDATE {} SET cover_path = ?1 WHERE item_id = ?2", table);
        sqlx::query(&query).bind(&p).bind(&id).execute(&db).await
    });
}

/// Dispatch to entity-specific save function.
/// Returns `Ok(())` on success, `Err(SaveError::Duplicate)` on duplicate.
pub fn save_from_provider(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    data_dir: &str,
    item_type: ItemType,
    result: &AddResult,
    selection: usize,
) -> Result<(), SaveError> {
    match item_type {
        ItemType::Movie => movies::save(db, rt, data_dir, result, EDITIONS[selection]),
        ItemType::Cd => cds::save(db, rt, data_dir, result),
        ItemType::Game => games::save(db, rt, data_dir, result, PLATFORMS[selection]),
        ItemType::Book => books::save(db, rt, data_dir, result),
    }
}

/// Search provider by entity type.
pub fn do_provider_search(
    rt: &tokio::runtime::Runtime,
    item_type: ItemType,
    query: &str,
) -> Result<Vec<AddResult>, AppError> {
    let results = match item_type {
        ItemType::Movie => rt.block_on(async { provider::film_ru::search(query).await }),
        ItemType::Cd => rt.block_on(async { provider::deezer::search_albums(query).await }),
        ItemType::Game => rt.block_on(async { provider::wikipedia::search_games(query).await }),
        ItemType::Book => rt.block_on(async { provider::wikipedia::search_books(query).await }),
    };
    results.map(|list| {
        list.into_iter()
            .map(|r| AddResult {
                title: r.title,
                year: r.year,
                url: r.url,
                original_title: r.original_title,
                country: r.country,
            })
            .collect()
    })
}
