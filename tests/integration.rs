mod common;

use std::time::Duration;
use termwright::prelude::*;

/// Smoke test: app starts, shows tabs, can exit with 'q'.
#[tokio::test]
async fn test_app_starts_and_shows_tabs() {
    let (temp_dir, db_path) = common::temp_db_dir();
    let bin = common::shelfie_bin();

    let term = Terminal::builder()
        .size(120, 40)
        .working_dir(temp_dir.path())
        .spawn(&bin, &["--db", &db_path])
        .await
        .expect("failed to spawn shelfie-tui");

    term.expect("Фильмы")
        .timeout(Duration::from_secs(5))
        .await
        .expect("app did not show Фильмы tab");

    let screen = term.screen().await;
    assert!(screen.contains("Фильмы"), "missing Фильмы tab");
    assert!(screen.contains("Музыка"), "missing Музыка tab");

    term.send_key(Key::Char('q')).await.unwrap();
    term.wait_exit().await.unwrap();
}

/// Navigate to Music tab with '4'.
#[tokio::test]
async fn test_navigate_to_music() {
    let (temp_dir, db_path) = common::temp_db_dir();
    let bin = common::shelfie_bin();

    let term = Terminal::builder()
        .size(120, 40)
        .working_dir(temp_dir.path())
        .spawn(&bin, &["--db", &db_path])
        .await
        .expect("failed to spawn shelfie-tui");

    term.expect("Фильмы")
        .timeout(Duration::from_secs(5))
        .await
        .unwrap();

    term.send_key(Key::Char('4')).await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;

    term.expect("Музыка")
        .timeout(Duration::from_secs(3))
        .await
        .expect("should navigate to Музыка tab");

    term.send_key(Key::Char('q')).await.unwrap();
    term.wait_exit().await.unwrap();
}

/// Help screen opens with '?' and returns to library with Esc.
#[tokio::test]
async fn test_help_screen() {
    let (temp_dir, db_path) = common::temp_db_dir();
    let bin = common::shelfie_bin();

    let term = Terminal::builder()
        .size(120, 40)
        .working_dir(temp_dir.path())
        .spawn(&bin, &["--db", &db_path])
        .await
        .expect("failed to spawn shelfie-tui");

    term.expect("Фильмы")
        .timeout(Duration::from_secs(5))
        .await
        .unwrap();

    // Open help with '?'
    term.send_key(Key::Char('?')).await.unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;

    let screen = term.screen().await;
    let text = screen.text();
    let head: Vec<&str> = text.lines().take(5).collect();
    assert!(
        text.contains("Справка") || text.contains("хоткеи"),
        "help screen missing expected text. Top 5 lines: {:?}",
        head,
    );

    // Return to library and exit
    term.send_key(Key::Escape).await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    term.send_key(Key::Char('q')).await.unwrap();
    term.wait_exit().await.unwrap();
}
