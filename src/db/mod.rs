pub mod book;
pub mod cd;
pub mod game;
pub mod models;
pub mod movie;
pub mod queries;

use sqlx::sqlite::SqlitePoolOptions;

pub async fn init(path: &str) -> Result<sqlx::SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&format!("sqlite:{}?mode=rwc", path))
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
