use crate::db;
use crate::db::models::GameDetails;
use crate::provider;
use crate::tui::state::{AddResult, ItemType};

use super::{SaveError, download_cover_and_save};

/// Save a game from provider search result + platform.
/// Returns `Ok(())` on success, `Err(SaveError::Duplicate)` on duplicate.
pub fn save(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    data_dir: &str,
    result: &AddResult,
    platform: &str,
) -> Result<(), SaveError> {
    let data = rt.block_on(async { provider::wikipedia::get_game_details(&result.url).await });

    let (title, _year) = match &data {
        Ok(data) => (data.title.clone(), data.year),
        Err(_) => (result.title.clone(), None),
    };

    let dup = rt.block_on(async { db::queries::find_duplicate_game(db, &title, platform).await });
    if let Ok(Some(_)) = dup {
        return Err(SaveError::Duplicate {
            title,
            platform: Some(platform.to_string()),
        });
    }

    match data {
        Ok(data) => {
            let cover_url = data.cover_url.clone();
            let create_result = rt.block_on(async {
                db::queries::create_game(
                    db,
                    &data.title,
                    None,
                    data.year,
                    data.description.as_deref(),
                    &GameDetails {
                        item_id: String::new(),
                        platform: Some(platform.to_string()),
                        developer: data.developer,
                        publisher: data.publisher,
                        genres: None,
                        modes: None,
                        cover_url: data.cover_url,
                        cover_path: None,
                    },
                )
                .await
            });
            if let (Ok(item), Some(url)) = (&create_result, &cover_url) {
                download_cover_and_save(data_dir, db, rt, url, &item.id, ItemType::Game);
            }
        }
        Err(_) => {
            let _ = rt.block_on(async {
                db::queries::create_game(
                    db,
                    &result.title,
                    None,
                    None,
                    None,
                    &GameDetails {
                        item_id: String::new(),
                        platform: Some(platform.to_string()),
                        developer: None,
                        publisher: None,
                        genres: None,
                        modes: None,
                        cover_url: None,
                        cover_path: None,
                    },
                )
                .await
            });
        }
    }
    Ok(())
}
