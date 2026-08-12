mod app;
mod config;
mod db;
mod error;
mod items;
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

    // Tokio runtime for async DB operations (runs on its own thread pool)
    let rt = tokio::runtime::Runtime::new()?;
    let db = rt.block_on(db::init(&db_path))?;

    // Terminal setup
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    stdout().execute(EnableMouseCapture)?;
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(stdout()))?;

    let data_dir = std::path::Path::new(&db_path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());

    let result = app::AppState::new(db, rt, data_dir).run(&mut terminal);

    // Terminal cleanup
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    stdout().execute(DisableMouseCapture)?;

    result?;
    Ok(())
}
