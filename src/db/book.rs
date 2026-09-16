use crate::db::models::BookDetails;
use sqlx::SqlitePool;
use uuid::Uuid;

use super::queries::get_item;

pub async fn find_duplicate_book(
    pool: &SqlitePool,
    title: &str,
    author: Option<&str>,
    exclude_id: Option<&str>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT li.id FROM library_items li \
         JOIN book_details bd ON li.id = bd.item_id \
         WHERE li.item_type = 'book' AND li.title = ?1 \
         AND (?2 IS NULL OR bd.author = ?2) \
         AND (?3 IS NULL OR li.id != ?3) LIMIT 1",
    )
    .bind(title)
    .bind(author)
    .bind(exclude_id)
    .fetch_optional(pool)
    .await
}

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
        "INSERT INTO book_details (item_id, author, pages, publisher, isbn, genres) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(&id)
    .bind(&details.author)
    .bind(details.pages)
    .bind(&details.publisher)
    .bind(&details.isbn)
    .bind(&details.genres)
    .execute(pool)
    .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

pub async fn update_book(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &BookDetails,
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
        "UPDATE book_details SET author = ?2, pages = ?3, publisher = ?4, isbn = ?5, genres = ?6 \
         WHERE item_id = ?1",
    )
    .bind(id)
    .bind(&details.author)
    .bind(details.pages)
    .bind(&details.publisher)
    .bind(&details.isbn)
    .bind(&details.genres)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn get_book_details(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<BookDetails>, sqlx::Error> {
    sqlx::query_as::<_, BookDetails>("SELECT * FROM book_details WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}
