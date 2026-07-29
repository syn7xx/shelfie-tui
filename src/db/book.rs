use crate::db::models::BookDetails;
use sqlx::SqlitePool;
use uuid::Uuid;

use super::queries::get_item;

#[allow(dead_code)]
pub async fn find_duplicate_book(
    pool: &SqlitePool,
    title: &str,
    author: Option<&str>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT li.id FROM library_items li \
         JOIN book_details bd ON li.id = bd.item_id \
         WHERE li.item_type = 'book' AND li.title = ?1 \
         AND (?2 IS NULL OR bd.author = ?2) LIMIT 1",
    )
    .bind(title)
    .bind(author)
    .fetch_optional(pool)
    .await
}

#[allow(dead_code)]
pub async fn create_book(
    pool: &SqlitePool,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &BookDetails,
) -> Result<crate::db::models::LibraryItem, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO library_items (id, item_type, title, original_title, year, description) \
         VALUES (?1, 'book', ?2, ?3, ?4, ?5)",
    )
    .bind(&id)
    .bind(title)
    .bind(original_title)
    .bind(year)
    .bind(description)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO book_details (item_id, author, pages, publisher, isbn, genres, cover_path) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )
    .bind(&id)
    .bind(&details.author)
    .bind(details.pages)
    .bind(&details.publisher)
    .bind(&details.isbn)
    .bind(&details.genres)
    .bind(&details.cover_path)
    .execute(pool)
    .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

#[allow(dead_code)]
pub async fn get_book_details(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<BookDetails>, sqlx::Error> {
    sqlx::query_as::<_, BookDetails>("SELECT * FROM book_details WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}
