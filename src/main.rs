mod app;
mod config;
mod db;
mod error;
mod i18n;
mod items;
mod logging;
mod provider;
mod tui;

use crossterm::{
    ExecutableCommand,
    event::{DisableMouseCapture, EnableMouseCapture},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::backend::CrosstermBackend;
use std::io::stdout;

use clap::Parser;

#[derive(clap::Parser)]
struct Args {
    /// Path to SQLite database file
    #[arg(long, default_value = "~/.shelfie-tui/shelfie.db")]
    db: String,
}

fn resolve_path(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return format!("{}/{}", home.trim_end_matches('/'), rest);
        }
    }
    path.to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let db_path = resolve_path(&args.db);

    // Ensure data directory exists
    if let Some(parent) = std::path::Path::new(&db_path).parent() {
        std::fs::create_dir_all(parent)?;
        std::fs::create_dir_all(parent.join("covers/movie"))?;
        std::fs::create_dir_all(parent.join("covers/cd"))?;
        std::fs::create_dir_all(parent.join("covers/game"))?;
        std::fs::create_dir_all(parent.join("covers/book"))?;
    }

    let data_dir = std::path::Path::new(&db_path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());

    // File logging (rotates daily / by size, keeps last 7 files).
    let _logger = logging::init(&data_dir)?;
    log::info!("starting shelfie-tui (data_dir={data_dir})");

    // Load config (create with defaults on first run)
    let (mut config, created) = config::Config::load(&data_dir)?;
    log::info!("config loaded (created={created})");

    // Tokio runtime for async DB operations (runs on its own thread pool)
    let rt = tokio::runtime::Runtime::new()?;
    let db = rt.block_on(db::init(&db_path))?;
    log::info!("database ready");

    // One-time theme migration from DB app_settings to config.toml
    if created {
        if let Ok(Some(theme)) = rt.block_on(async { db::queries::get_setting(&db, "theme").await })
        {
            config.theme = theme;
            let _ = config.save(&data_dir);
        }
    }

    // Terminal setup
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    stdout().execute(EnableMouseCapture)?;
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(stdout()))?;

    let result = app::AppState::new(db, rt, data_dir, config).run(&mut terminal);

    // Terminal cleanup
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    stdout().execute(DisableMouseCapture)?;

    result?;
    log::info!("shutting down");
    Ok(())
}
