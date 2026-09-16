pub mod books;
pub mod cds;
pub mod games;
pub mod manual;
pub mod movies;

use crate::db;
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

/// Download cover image bytes and save them into the `covers` table.
pub fn download_cover_and_save(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    cover_url: &str,
    item_id: &str,
) {
    log::info!("downloading cover for id={item_id}");
    let client = match reqwest::blocking::Client::builder()
        .user_agent("shelfie-tui/0.1")
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            log::warn!("failed to build http client: {e}");
            return;
        }
    };
    let response = match client.get(cover_url).send() {
        Ok(r) => r,
        Err(e) => {
            log::warn!("cover download failed for {item_id}: {e}");
            return;
        }
    };
    let bytes = match response.bytes() {
        Ok(b) => b,
        Err(e) => {
            log::warn!("failed to read cover body for {item_id}: {e}");
            return;
        }
    };
    let db = db.clone();
    let id = item_id.to_string();
    let _ = rt.block_on(async move { db::queries::save_cover(&db, &id, &bytes).await });
    log::debug!("cover saved to db for {item_id}");
}

/// Dispatch to entity-specific save function.
/// Returns `Ok(())` on success, `Err(SaveError::Duplicate)` on duplicate.
pub fn save_from_provider(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    item_type: ItemType,
    result: &AddResult,
    selection: usize,
) -> Result<(), SaveError> {
    match item_type {
        ItemType::Movie => movies::save(db, rt, result, EDITIONS[selection]),
        ItemType::Cd => cds::save(db, rt, result),
        ItemType::Game => games::save(db, rt, result, PLATFORMS[selection]),
        ItemType::Book => books::save(db, rt, result),
    }
}

/// Search provider by entity type.
pub fn do_provider_search(
    rt: &tokio::runtime::Runtime,
    item_type: ItemType,
    query: &str,
) -> Result<Vec<AddResult>, AppError> {
    log::info!("provider search: {} query={query:?}", item_type.as_str());
    let results = match item_type {
        ItemType::Movie => rt.block_on(async { provider::film_ru::search(query).await }),
        ItemType::Cd => rt.block_on(async { provider::deezer::search_albums(query).await }),
        ItemType::Game => rt.block_on(async { provider::wikipedia::search_games(query).await }),
        ItemType::Book => rt.block_on(async { provider::wikipedia::search_books(query).await }),
    };
    match &results {
        Ok(list) => log::debug!("provider search returned {} results", list.len()),
        Err(e) => log::warn!("provider search failed: {e}"),
    }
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
