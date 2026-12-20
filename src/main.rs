mod app;
mod backup;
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

    /// Export library to a JSON backup file and exit
    #[arg(long, value_name = "FILE_PATH", conflicts_with = "import")]
    export: Option<String>,

    /// Import library from a JSON backup file and exit
    #[arg(long, value_name = "FILE_PATH")]
    import: Option<String>,

    /// Replace existing library on import (default is merge)
    #[arg(long, requires = "import")]
    replace: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let db_path = backup::resolve_path(&args.db);

    // Ensure data directory exists
    if let Some(parent) = std::path::Path::new(&db_path).parent() {
        std::fs::create_dir_all(parent)?;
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

    if let Some(path) = args.export.as_ref() {
        let p = backup::resolve_path(path);
        match rt.block_on(backup::export_json(&db, &p)) {
            Ok(n) => {
                println!("Exported {n} items to {p}");
                return Ok(());
            }
            Err(e) => return Err(format!("Export failed: {e}").into()),
        }
    }

    if let Some(path) = args.import.as_ref() {
        let p = backup::resolve_path(path);
        let mode = if args.replace {
            backup::ImportMode::Replace
        } else {
            backup::ImportMode::Merge
        };
        match rt.block_on(backup::import_json(&db, &p, mode)) {
            Ok(s) => {
                println!("Imported {} items, skipped {}", s.imported, s.skipped);
                return Ok(());
            }
            Err(e) => return Err(format!("Import failed: {e}").into()),
        }
    }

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

    // Terminal cleanup. Best-effort: if the terminal was already closed
    // (session ended / pty hung up), these calls fail with EIO and there is
    // nothing left to restore, so don't turn a clean shutdown into an error.
    let _ = disable_raw_mode();
    let _ = stdout().execute(LeaveAlternateScreen);
    let _ = stdout().execute(DisableMouseCapture);

    result?;
    log::info!("shutting down");
    Ok(())
}
