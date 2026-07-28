use crate::db::models::{CdDetails, GameDetails, LibraryItem, MovieDetails, UserItem};
use sqlx::SqlitePool;
use uuid::Uuid;

pub struct ListRow {
    pub item: LibraryItem,
    pub user: Option<UserItem>,
    pub edition: Option<String>,
    pub cd_artist: Option<String>,
    pub cd_album_type: Option<String>,
    pub game_platform: Option<String>,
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
               gd.platform as game_platform
        FROM library_items li
        LEFT JOIN user_item ui ON li.id = ui.item_id
        LEFT JOIN movie_details md ON li.id = md.item_id
        LEFT JOIN cd_details cd ON li.id = cd.item_id
        LEFT JOIN game_details gd ON li.id = gd.item_id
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
            ListRow {
                item,
                user,
                edition,
                cd_artist,
                cd_album_type,
                game_platform,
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

pub async fn get_movie_details(
    pool: &SqlitePool,
    item_id: &str,
) -> Result<Option<MovieDetails>, sqlx::Error> {
    sqlx::query_as::<_, MovieDetails>("SELECT * FROM movie_details WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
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

// ---- Create ----

pub async fn find_duplicate_movie(
    pool: &SqlitePool,
    title: &str,
    year: Option<i32>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM library_items WHERE item_type = 'movie' AND title = ?1 AND (?2 IS NULL OR year = ?2) LIMIT 1"
    )
        .bind(title)
        .bind(year)
        .fetch_optional(pool)
        .await
}

pub async fn find_duplicate_cd(
    pool: &SqlitePool,
    title: &str,
    year: Option<i32>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM library_items WHERE item_type = 'cd' AND title = ?1 AND (?2 IS NULL OR year = ?2) LIMIT 1"
    )
        .bind(title)
        .bind(year)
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
) -> Result<LibraryItem, sqlx::Error> {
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
        "INSERT INTO movie_details (item_id, runtime_min, countries, genres, edition_type, director, cover_path) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
    )
        .bind(&id)
        .bind(details.runtime_min)
        .bind(&details.countries)
        .bind(&details.genres)
        .bind(&details.edition_type)
        .bind(&details.director)
        .bind(&details.cover_path)
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

pub async fn create_cd(
    pool: &SqlitePool,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
    details: &CdDetails,
) -> Result<LibraryItem, sqlx::Error> {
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
        "INSERT INTO cd_details (item_id, artist, album_type, label, catalog_number, cd_format, disc_count, genres, countries, deezer_id, rating, comment, cover_path) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)"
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
        .bind(&details.cover_path)
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
}

pub async fn find_duplicate_game(
    pool: &SqlitePool,
    title: &str,
    platform: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        "SELECT li.id FROM library_items li JOIN game_details gd ON li.id = gd.item_id WHERE li.item_type = 'game' AND li.title = ?1 AND gd.platform = ?2 LIMIT 1"
    )
        .bind(title)
        .bind(platform)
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
) -> Result<LibraryItem, sqlx::Error> {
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
        "INSERT INTO game_details (item_id, platform, developer, publisher, cover_url, cover_path) VALUES (?1, ?2, ?3, ?4, ?5, ?6)"
    )
        .bind(&id)
        .bind(&details.platform)
        .bind(&details.developer)
        .bind(&details.publisher)
        .bind(&details.cover_url)
        .bind(&details.cover_path)
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO user_item (item_id) VALUES (?1)")
        .bind(&id)
        .execute(pool)
        .await?;

    get_item(pool, &id).await.map(|o| o.unwrap())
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

// ---- Update ----

#[allow(dead_code)]
pub async fn update_item(
    pool: &SqlitePool,
    id: &str,
    title: &str,
    original_title: Option<&str>,
    year: Option<i32>,
    description: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE library_items SET title = ?2, original_title = ?3, year = ?4, description = ?5, updated_at = datetime('now') WHERE id = ?1"
    )
        .bind(id)
        .bind(title)
        .bind(original_title)
        .bind(year)
        .bind(description)
        .execute(pool)
        .await?;
    Ok(())
}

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
