use crate::db;
use crate::db::models::BookDetails;
use crate::provider;
use crate::tui::state::{AddResult, ItemType};

use super::{SaveError, download_cover_and_save};

/// Save a book from Wikipedia search result.
/// Returns `Ok(())` on success, `Err(SaveError::Duplicate)` on duplicate.
pub fn save(
    db: &sqlx::SqlitePool,
    rt: &tokio::runtime::Runtime,
    data_dir: &str,
    result: &AddResult,
) -> Result<(), SaveError> {
    let data = rt.block_on(async { provider::wikipedia::get_book_details(&result.url).await });

    let (title, author, _year) = match &data {
        Ok(data) => (data.title.clone(), data.author.clone(), data.year),
        Err(_) => (result.title.clone(), result.original_title.clone(), None),
    };

    let dup = rt
        .block_on(async { db::queries::find_duplicate_book(db, &title, author.as_deref()).await });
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
                db::queries::create_book(
                    db,
                    &data.title,
                    None,
                    data.year,
                    data.description.as_deref(),
                    &BookDetails {
                        item_id: String::new(),
                        author: data.author,
                        pages: data.pages,
                        publisher: data.publisher,
                        isbn: data.isbn,
                        genres: if data.subjects.is_empty() {
                            None
                        } else {
                            Some(data.subjects.join(", "))
                        },
                        cover_path: None,
                    },
                )
                .await
            });
            if let (Ok(item), Some(url)) = (&create_result, &cover_url) {
                download_cover_and_save(data_dir, db, rt, url, &item.id, ItemType::Book);
            }
        }
        Err(_) => {
            let _ = rt.block_on(async {
                db::queries::create_book(
                    db,
                    &result.title,
                    None,
                    result.year.as_deref().and_then(|s| s.parse().ok()),
                    None,
                    &BookDetails {
                        item_id: String::new(),
                        author: result.original_title.clone(),
                        pages: None,
                        publisher: None,
                        isbn: None,
                        genres: None,
                        cover_path: None,
                    },
                )
                .await
            });
        }
    }
    Ok(())
}
