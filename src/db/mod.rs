pub mod book;
pub mod cd;
pub mod cover;
pub mod game;
pub mod models;
pub mod movie;
pub mod queries;

use sqlx::sqlite::SqlitePoolOptions;

pub async fn init(path: &str) -> Result<sqlx::SqlitePool, sqlx::Error> {
    log::info!("initializing database at {path}");
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&format!("sqlite:{}?mode=rwc", path))
        .await?;
    log::info!("database connected, applying migrations");
    if let Err(e) = sqlx::migrate!("./migrations").run(&pool).await {
        log::error!("database migration failed: {e}");
        return Err(e.into());
    }
    log::info!("database migrations applied");
    Ok(pool)
}
