use crate::db::models::MovieDetails;
use sqlx::SqlitePool;
use uuid::Uuid;

use super::queries::get_item;

pub async fn find_duplicate_movie(
    pool: &SqlitePool,
    title: &str,
    year: Option<i32>,
    exclude_id: Option<&str>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM library_items WHERE item_type = 'movie' AND title = ?1 \
         AND (?2 IS NULL OR year = ?2) AND (?3 IS NULL OR id != ?3) LIMIT 1",
    )
    .bind(title)
    .bind(year)
    .bind(exclude_id)
    .fetch_optional(pool)
    .await
}

pub async fn create_movie(
    pool: &SqlitePool,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &MovieDetails,
) -> Result<crate::db::models::LibraryItem, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO library_items (id, item_type, title, original_title, year, description) VALUES (?1, 'movie', ?2, ?3, ?4, ?5)"
    )
        .bind(&id)
        .bind(title)
        .bind(original_title)
        .bind(year)
        .bind(description)
        .execute(pool)
        .await?;

    sqlx::query(
        "INSERT INTO movie_details (item_id, runtime_min, countries, genres, edition_type, director) VALUES (?1, ?2, ?3, ?4, ?5, ?6)"
    )
        .bind(&id)
        .bind(details.runtime_min)
        .bind(&details.countries)
        .bind(&details.genres)
        .bind(&details.edition_type)
        .bind(&details.director)
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

pub async fn update_movie(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &MovieDetails,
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
        "UPDATE movie_details SET runtime_min = ?2, countries = ?3, genres = ?4, edition_type = ?5, \
         director = ?6 WHERE item_id = ?1",
    )
    .bind(id)
    .bind(details.runtime_min)
    .bind(&details.countries)
    .bind(&details.genres)
    .bind(&details.edition_type)
    .bind(&details.director)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn get_movie_details(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<MovieDetails>, sqlx::Error> {
    sqlx::query_as::<_, MovieDetails>("SELECT * FROM movie_details WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}
