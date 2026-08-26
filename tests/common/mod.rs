// Shared helpers used by multiple test crates — each crate uses a subset.
#![allow(dead_code)]

use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Position};
use shelfie_tui::tui::state::{AddResult, DetailData, ItemType, ListItem};

pub const W: u16 = 120;
pub const H: u16 = 40;

/// Render a closure to a TestBackend buffer and return the text representation.
pub fn draw<F>(render: F) -> String
where
    F: FnOnce(&mut ratatui::Frame),
{
    let backend = TestBackend::new(W, H);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(render).unwrap();
    buffer_to_text(terminal.backend().buffer(), W, H)
}

/// Convert a ratatui Buffer to a plain text string for assertions.
/// Trims trailing whitespace from each line.
pub fn buffer_to_text(buffer: &Buffer, width: u16, height: u16) -> String {
    let mut lines = Vec::new();
    for y in 0..height {
        let mut line = String::new();
        for x in 0..width {
            if let Some(cell) = buffer.cell(Position::new(x, y)) {
                line.push_str(cell.symbol());
            }
        }
        lines.push(line.trim_end().to_string());
    }
    lines.join("\n")
}

// ── Test data constructors ──

pub fn make_theme() -> shelfie_tui::tui::theme::Theme {
    shelfie_tui::tui::theme::Theme::default()
}

pub fn make_config() -> shelfie_tui::config::Config {
    shelfie_tui::config::Config::default()
}

pub fn make_movie_items() -> Vec<ListItem> {
    vec![
        ListItem {
            id: "movie-1".into(),
            title: "Начало".into(),
            year: Some(2010),
            status: "done".into(),
            rating: Some(9),
            edition: Some("Blu-ray".into()),
            artist: None,
            album_type: None,
            platform: None,
            book_author: None,
        },
        ListItem {
            id: "movie-2".into(),
            title: "Матрица".into(),
            year: Some(1999),
            status: "in_progress".into(),
            rating: None,
            edition: Some("4K UHD".into()),
            artist: None,
            album_type: None,
            platform: None,
            book_author: None,
        },
    ]
}

pub fn make_cd_items() -> Vec<ListItem> {
    vec![ListItem {
        id: "cd-1".into(),
        title: "Random Access Memories".into(),
        year: Some(2013),
        status: "planned".into(),
        rating: Some(8),
        edition: None,
        artist: Some("Daft Punk".into()),
        album_type: Some("LP".into()),
        platform: None,
        book_author: None,
    }]
}

pub fn make_movie_detail() -> DetailData {
    DetailData {
        title: "Начало".into(),
        year: Some(2010),
        status: "done".into(),
        rating: Some(9),
        description: Some("Кобб — талантливый вор, лучший в опасном искусстве экстракции.".into()),
        runtime: Some(148),
        countries: "США, Великобритания".into(),
        genres: "фантастика, боевик".into(),
        director: Some("Кристофер Нолан".into()),
        edition: Some("Blu-ray".into()),
        item_type: ItemType::Movie,
        cd_artist: None,
        cd_album_type: None,
        cd_label: None,
        cd_format: None,
        cd_genres: None,
        game_platform: None,
        game_developer: None,
        game_publisher: None,
        book_author: None,
        book_publisher: None,
        book_isbn: None,
        book_pages: None,
        book_genres: None,
        has_cover: false,
    }
}

pub fn make_cd_detail() -> DetailData {
    DetailData {
        title: "Random Access Memories".into(),
        year: Some(2013),
        status: "done".into(),
        rating: Some(8),
        description: Some("Четвертый студийный альбом французского дуэта Daft Punk.".into()),
        runtime: None,
        countries: String::new(),
        genres: String::new(),
        director: None,
        edition: None,
        item_type: ItemType::Cd,
        cd_artist: Some("Daft Punk".into()),
        cd_album_type: Some("LP".into()),
        cd_label: Some("Columbia".into()),
        cd_format: Some("CD".into()),
        cd_genres: Some("electronic, disco, funk".into()),
        game_platform: None,
        game_developer: None,
        game_publisher: None,
        book_author: None,
        book_publisher: None,
        book_isbn: None,
        book_pages: None,
        book_genres: None,
        has_cover: false,
    }
}

pub fn make_book_items() -> Vec<ListItem> {
    vec![
        ListItem {
            id: "book-1".into(),
            title: "Мастер и Маргарита".into(),
            year: Some(1966),
            status: "done".into(),
            rating: Some(10),
            edition: None,
            artist: None,
            album_type: None,
            platform: None,
            book_author: Some("Михаил Булгаков".into()),
        },
        ListItem {
            id: "book-2".into(),
            title: "Преступление и наказание".into(),
            year: Some(1866),
            status: "in_progress".into(),
            rating: None,
            edition: None,
            artist: None,
            album_type: None,
            platform: None,
            book_author: Some("Фёдор Достоевский".into()),
        },
    ]
}

pub fn make_book_detail() -> DetailData {
    DetailData {
        title: "Мастер и Маргарита".into(),
        year: Some(1966),
        status: "done".into(),
        rating: Some(10),
        description: Some("Роман Михаила Булгакова о визите дьявола в Москву.".into()),
        runtime: None,
        countries: String::new(),
        genres: String::new(),
        director: None,
        edition: None,
        item_type: ItemType::Book,
        cd_artist: None,
        cd_album_type: None,
        cd_label: None,
        cd_format: None,
        cd_genres: None,
        game_platform: None,
        game_developer: None,
        game_publisher: None,
        book_author: Some("Михаил Булгаков".into()),
        book_publisher: Some("YMCA-Press".into()),
        book_isbn: Some("978-5-389-01663-2".into()),
        book_pages: Some(480),
        book_genres: Some("satire, fantasy, romance".into()),
        has_cover: false,
    }
}

pub fn make_book_detail_minimal() -> DetailData {
    DetailData {
        title: "Война и мир".into(),
        year: None,
        status: "planned".into(),
        rating: None,
        description: None,
        runtime: None,
        countries: String::new(),
        genres: String::new(),
        director: None,
        edition: None,
        item_type: ItemType::Book,
        cd_artist: None,
        cd_album_type: None,
        cd_label: None,
        cd_format: None,
        cd_genres: None,
        game_platform: None,
        game_developer: None,
        game_publisher: None,
        book_author: None,
        book_publisher: None,
        book_isbn: None,
        book_pages: None,
        book_genres: None,
        has_cover: false,
    }
}

pub fn make_add_results() -> Vec<AddResult> {
    vec![
        AddResult {
            title: "Начало".into(),
            year: Some("2010".into()),
            url: "https://film.ru/1".into(),
            original_title: Some("Inception".into()),
            country: Some("США".into()),
        },
        AddResult {
            title: "Начало времён".into(),
            year: Some("2009".into()),
            url: "https://film.ru/2".into(),
            original_title: Some("Year One".into()),
            country: Some("США".into()),
        },
    ]
}

/// Set up a temporary SQLite database with all migrations applied.
/// Returns the pool and the TempDir (kept alive to prevent cleanup).
pub async fn setup_db() -> (sqlx::SqlitePool, tempfile::TempDir) {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("test.db");
    let pool = shelfie_tui::db::init(path.to_str().unwrap()).await.unwrap();
    (pool, tmp)
}
