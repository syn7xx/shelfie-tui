use crate::db;
use crate::db::models::MovieDetails;
use crate::provider;
use crate::tui::state::AddResult;

use super::{SaveError, download_cover_and_save};

/// Save a movie from provider search result + edition.
/// Returns `Ok(())` on success, `Err(SaveError::Duplicate)` on duplicate.
pub fn save(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    result: &AddResult,
    edition: &str,
) -> Result<(), SaveError> {
    let data = rt.block_on(async { provider::film_ru::get_details(&result.url).await });

    let (title, year) = match &data {
        Ok(data) => (data.title.clone(), data.year),
        Err(_) => (result.title.clone(), None),
    };

    let dup =
        rt.block_on(async { db::queries::find_duplicate_movie(db, &title, year, None).await });
    if let Ok(Some(_)) = dup {
        return Err(SaveError::Duplicate {
            title,
            platform: None,
        });
    }

    match data {
        Ok(data) => {
            let cover_url = data.cover_url.clone();
            let create_result = rt.block_on(async {
                db::queries::create_movie(
                    db,
                    &data.title,
                    data.original_title.as_deref(),
                    data.year,
                    data.description.as_deref(),
                    &MovieDetails {
                        item_id: String::new(),
                        runtime_min: data.runtime_min,
                        countries: Some(data.countries.join(", ")),
                        genres: Some(data.genres.join(", ")),
                        edition_type: Some(edition.to_string()),
                        director: data.director.clone(),
                    },
                )
                .await
            });
            if let (Ok(item), Some(url)) = (&create_result, &cover_url) {
                download_cover_and_save(db, rt, url, &item.id);
            }
        }
        Err(_) => {
            let _ = rt.block_on(async {
                db::queries::create_movie(
                    db,
                    &result.title,
                    None,
                    result.year.as_deref().and_then(|s| s.parse().ok()),
                    None,
                    &MovieDetails {
                        item_id: String::new(),
                        runtime_min: None,
                        countries: None,
                        genres: None,
                        edition_type: Some(edition.to_string()),
                        director: None,
                    },
                )
                .await
            });
        }
    }
    Ok(())
}
