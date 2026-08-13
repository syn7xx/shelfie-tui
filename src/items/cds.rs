use crate::db;
use crate::db::models::CdDetails;
use crate::provider;
use crate::tui::state::{AddResult, ItemType};

use super::{SaveError, download_cover_and_save};

/// Save a CD/album from provider search result.
/// Returns `Ok(())` on success, `Err(SaveError::Duplicate)` on duplicate.
pub fn save(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    data_dir: &str,
    result: &AddResult,
) -> Result<(), SaveError> {
    let id = result
        .url
        .rsplit('/')
        .next()
        .and_then(|s| s.parse::<i64>().ok());
    let Some(id) = id else {
        return Ok(());
    };
    let data = rt.block_on(async { provider::deezer::get_album_details(id).await });
    let Ok(data) = data else {
        return Ok(());
    };
    let dup =
        rt.block_on(async { db::queries::find_duplicate_cd(db, &data.title, data.year).await });
    if let Ok(Some(_)) = dup {
        return Err(SaveError::Duplicate {
            title: data.title.clone(),
            platform: None,
        });
    }
    let cover_url = data.cover_url.clone();
    let create_result = rt.block_on(async {
        db::queries::create_cd(
            db,
            &data.title,
            None,
            data.year,
            None,
            &CdDetails {
                item_id: String::new(),
                artist: data.artist,
                album_type: data.album_type,
                label: data.label,
                catalog_number: None,
                cd_format: None,
                disc_count: None,
                genres: Some(data.genres.join(", ")),
                countries: None,
                deezer_id: data.deezer_id,
                rating: None,
                comment: None,
                cover_path: None,
            },
        )
        .await
    });
    if let (Ok(item), Some(url)) = (&create_result, &cover_url) {
        download_cover_and_save(data_dir, db, rt, url, &item.id, ItemType::Cd);
    }
    Ok(())
}
