mod app;
mod config;
mod db;
mod error;
mod provider;
mod tui;

use crossterm::{
    ExecutableCommand,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::backend::CrosstermBackend;
use std::io::stdout;

use clap::Parser;

#[derive(clap::Parser)]
struct Args {
    /// Path to SQLite database file
    #[arg(long, default_value = "shelfie.db")]
    db: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Tokio runtime for async DB operations (runs on its own thread pool)
    let rt = tokio::runtime::Runtime::new()?;
    let db = rt.block_on(db::init(&args.db))?;

    // Terminal setup
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = ratatui::Terminal::new(CrosstermBackend::new(stdout()))?;

    let result = app::AppState::new(db, rt).run(&mut terminal);

    // Terminal cleanup
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;

    result?;
    Ok(())
}
