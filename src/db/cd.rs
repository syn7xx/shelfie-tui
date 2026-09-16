use crate::db::models::CdDetails;
use sqlx::SqlitePool;
use uuid::Uuid;

use super::queries::get_item;

pub async fn find_duplicate_cd(
    pool: &SqlitePool,
    title: &str,
    year: Option<i32>,
    exclude_id: Option<&str>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM library_items WHERE item_type = 'cd' AND title = ?1 \
         AND (?2 IS NULL OR year = ?2) AND (?3 IS NULL OR id != ?3) LIMIT 1",
    )
    .bind(title)
    .bind(year)
    .bind(exclude_id)
    .fetch_optional(pool)
    .await
}

pub async fn create_cd(
    pool: &SqlitePool,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &CdDetails,
) -> Result<crate::db::models::LibraryItem, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO library_items (id, item_type, title, original_title, year, description) VALUES (?1, 'cd', ?2, ?3, ?4, ?5)"
    )
        .bind(&id)
        .bind(title)
        .bind(original_title)
        .bind(year)
        .bind(description)
        .execute(pool)
        .await?;

    sqlx::query(
        "INSERT INTO cd_details (item_id, artist, album_type, label, catalog_number, cd_format, disc_count, genres, countries, deezer_id, rating, comment) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)"
    )
        .bind(&id)
        .bind(&details.artist)
        .bind(&details.album_type)
        .bind(&details.label)
        .bind(&details.catalog_number)
        .bind(&details.cd_format)
        .bind(details.disc_count)
        .bind(&details.genres)
        .bind(&details.countries)
        .bind(details.deezer_id)
        .bind(details.rating)
        .bind(&details.comment)
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

pub async fn update_cd(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &CdDetails,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    sqlx::query(
        "UPDATE library_items SET title = ?2, original_title = ?3, year = ?4, description = ?5, \
         updated_at = datetime('now') WHERE id = ?1",
    )
    .bind(id)
    .bind(title)
    .bind(original_title)
    .bind(year)
    .bind(description)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE cd_details SET artist = ?2, album_type = ?3, label = ?4, catalog_number = ?5, \
         cd_format = ?6, disc_count = ?7, genres = ?8 WHERE item_id = ?1",
    )
    .bind(id)
    .bind(&details.artist)
    .bind(&details.album_type)
    .bind(&details.label)
    .bind(&details.catalog_number)
    .bind(&details.cd_format)
    .bind(details.disc_count)
    .bind(&details.genres)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn get_cd_details(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<CdDetails>, sqlx::Error> {
    sqlx::query_as::<_, CdDetails>("SELECT * FROM cd_details WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}
