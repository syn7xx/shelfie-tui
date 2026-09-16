use crate::db::models::GameDetails;
use sqlx::SqlitePool;
use uuid::Uuid;

use super::queries::get_item;

pub async fn find_duplicate_game(
    pool: &SqlitePool,
    title: &str,
    platform: &str,
    exclude_id: Option<&str>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT li.id FROM library_items li JOIN game_details gd ON li.id = gd.item_id \
         WHERE li.item_type = 'game' AND li.title = ?1 AND gd.platform = ?2 \
         AND (?3 IS NULL OR li.id != ?3) LIMIT 1",
    )
    .bind(title)
    .bind(platform)
    .bind(exclude_id)
    .fetch_optional(pool)
    .await
}

pub async fn create_game(
    pool: &SqlitePool,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &GameDetails,
) -> Result<crate::db::models::LibraryItem, sqlx::Error> {
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO library_items (id, item_type, title, original_title, year, description) VALUES (?1, 'game', ?2, ?3, ?4, ?5)"
    )
        .bind(&id)
        .bind(title)
        .bind(original_title)
        .bind(year)
        .bind(description)
        .execute(pool)
        .await?;

    sqlx::query(
        "INSERT INTO game_details (item_id, platform, developer, publisher, cover_url) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
        .bind(&id)
        .bind(&details.platform)
        .bind(&details.developer)
        .bind(&details.publisher)
        .bind(&details.cover_url)
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

pub async fn update_game(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &GameDetails,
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
        "UPDATE game_details SET platform = ?2, developer = ?3, publisher = ?4 WHERE item_id = ?1",
    )
    .bind(id)
    .bind(&details.platform)
    .bind(&details.developer)
    .bind(&details.publisher)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn get_game_details(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<GameDetails>, sqlx::Error> {
    sqlx::query_as::<_, GameDetails>("SELECT * FROM game_details WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}
