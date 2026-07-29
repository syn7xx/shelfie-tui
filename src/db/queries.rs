use crate::db::models::{LibraryItem, UserItem};
use sqlx::SqlitePool;

pub struct ListRow {
    pub item: LibraryItem,
    pub user: Option<UserItem>,
    pub edition: Option<String>,
    pub cd_artist: Option<String>,
    pub cd_album_type: Option<String>,
    pub game_platform: Option<String>,
    pub book_author: Option<String>,
}

// ---- List ----

pub async fn list_items(
    pool: &SqlitePool,
    item_type: Option<&str>,
    status: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<ListRow>, sqlx::Error> {
    let query = "
        SELECT li.*, ui.item_id as ui_item_id, ui.status as ui_status,
               ui.rating as ui_rating, ui.comment as ui_comment,
               ui.started_at as ui_started_at, ui.finished_at as ui_finished_at,
               COALESCE(md.edition_type, cd.cd_format) as item_edition,
               cd.artist as cd_artist, cd.album_type as cd_album_type,
               gd.platform as game_platform,
               bd.author as book_author
        FROM library_items li
        LEFT JOIN user_item ui ON li.id = ui.item_id
        LEFT JOIN movie_details md ON li.id = md.item_id
        LEFT JOIN cd_details cd ON li.id = cd.item_id
        LEFT JOIN game_details gd ON li.id = gd.item_id
        LEFT JOIN book_details bd ON li.id = bd.item_id
        WHERE (?1 IS NULL OR li.item_type = ?1)
          AND (?2 IS NULL OR ui.status = ?2 OR (ui.status IS NULL AND ?2 = 'planned'))
          AND (?3 IS NULL OR li.title LIKE '%' || ?3 || '%')
        ORDER BY li.title
    ";

    let rows = sqlx::query(query)
        .bind(item_type)
        .bind(status)
        .bind(search)
        .fetch_all(pool)
        .await?;

    let items: Vec<ListRow> = rows
        .into_iter()
        .map(|row| {
            use sqlx::Row;
            let item = LibraryItem {
                id: row.get("id"),
                item_type: row.get("item_type"),
                title: row.get("title"),
                original_title: row.get("original_title"),
                year: row.get("year"),
                description: row.get("description"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            };
            let user = match row.try_get::<Option<String>, _>("ui_item_id") {
                Ok(Some(_)) => Some(UserItem {
                    item_id: row.get("ui_item_id"),
                    status: row.get("ui_status"),
                    rating: row.get("ui_rating"),
                    comment: row.get("ui_comment"),
                    started_at: row.get("ui_started_at"),
                    finished_at: row.get("ui_finished_at"),
                }),
                _ => None,
            };
            let edition: Option<String> = row.try_get("item_edition").ok();
            let cd_artist: Option<String> = row.try_get("cd_artist").ok();
            let cd_album_type: Option<String> = row.try_get("cd_album_type").ok();
            let game_platform: Option<String> = row.try_get("game_platform").ok();
            let book_author: Option<String> = row.try_get("book_author").ok();
            ListRow {
                item,
                user,
                edition,
                cd_artist,
                cd_album_type,
                game_platform,
                book_author,
            }
        })
        .collect();

    Ok(items)
}

// ---- Get by ID ----

pub async fn get_item(pool: &SqlitePool, id: &str) -> Result<Option<LibraryItem>, sqlx::Error> {
    sqlx::query_as::<_, LibraryItem>("SELECT * FROM library_items WHERE id = ?1")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn get_user_item(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<UserItem>, sqlx::Error> {
    sqlx::query_as::<_, UserItem>("SELECT * FROM user_item WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}

// ---- Update ----

pub async fn update_user_status(
    pool: &SqlitePool,
    item_id: &str,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE user_item SET status = ?2 WHERE item_id = ?1")
        .bind(item_id)
        .bind(status)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_user_rating(
    pool: &SqlitePool,
    item_id: &str,
    rating: Option<i32>,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE user_item SET rating = ?2 WHERE item_id = ?1")
        .bind(item_id)
        .bind(rating)
        .execute(pool)
        .await?;
    Ok(())
}

// ---- Delete ----

pub async fn delete_item(pool: &SqlitePool, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM library_items WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

// ---- Settings ----

pub async fn get_setting(pool: &SqlitePool, key: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>("SELECT value FROM app_settings WHERE key = ?1")
        .bind(key)
        .fetch_optional(pool)
        .await
}

pub async fn set_setting(pool: &SqlitePool, key: &str, value: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT OR REPLACE INTO app_settings (key, value) VALUES (?1, ?2)")
        .bind(key)
        .bind(value)
        .execute(pool)
        .await?;
    Ok(())
}

// ---- Re-exports (entity-specific queries moved to db/{movie,cd,game}.rs) ----

#[allow(unused_imports)]
pub use super::book::{create_book, find_duplicate_book, get_book_details};
pub use super::cd::{create_cd, find_duplicate_cd, get_cd_details};
pub use super::game::{create_game, find_duplicate_game, get_game_details};
pub use super::movie::{create_movie, find_duplicate_movie, get_movie_details};
