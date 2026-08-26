use sqlx::SqlitePool;

/// Insert or replace the cover image bytes for an item.
pub async fn save_cover(pool: &SqlitePool, item_id: &str, data: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO covers (item_id, data) VALUES (?1, ?2) \
         ON CONFLICT(item_id) DO UPDATE SET data = excluded.data",
    )
    .bind(item_id)
    .bind(data)
    .execute(pool)
    .await?;
    Ok(())
}

/// Fetch the cover image bytes for an item, if present.
pub async fn get_cover(pool: &SqlitePool, item_id: &str) -> Result<Option<Vec<u8>>, sqlx::Error> {
    sqlx::query_scalar::<_, Vec<u8>>("SELECT data FROM covers WHERE item_id = ?1")
        .bind(item_id)
        .fetch_optional(pool)
        .await
}
