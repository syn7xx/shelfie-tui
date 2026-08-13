mod common;

use shelfie_tui::tui::{
    screens::library,
    state::{ListItem, UiState},
};

#[test]
fn test_library_empty_movies() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Нет записей"), "empty hint");
    assert!(text.contains("Нажмите"), "press a to add");
    assert!(text.contains("shelfie"), "header with record count");
    assert!(text.contains("0 записей"), "zero records");
}

#[test]
fn test_library_empty_music() {
    let mut state = UiState::default();
    state.active_tab = 3;
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Нет записей"), "empty hint");
    assert!(text.contains("🎵"), "music tab emoji");
}

#[test]
fn test_library_shows_all_tabs() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Фильмы"), "movies tab");
    assert!(text.contains("Книги"), "books tab");
    assert!(text.contains("Игры"), "games tab");
    assert!(text.contains("Музыка"), "music tab");
}

#[test]
fn test_library_hides_disabled_tabs() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let mut config = common::make_config();
    config.tabs.book = false;
    config.tabs.cd = false;

    let text =
        common::draw(|f| library::render(f, &mut state, &Vec::new(), &theme, f.area(), &config));
    assert!(text.contains("Фильмы"), "movies tab still visible");
    assert!(text.contains("Игры"), "games tab still visible");
    assert!(!text.contains("Книги"), "books tab hidden");
    assert!(!text.contains("Музыка"), "music tab hidden");
}

// ── Column Headers ──

#[test]
fn test_library_movie_columns() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let items = common::make_movie_items();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Название"), "title col");
    assert!(text.contains("Год"), "year col");
    assert!(text.contains("Статус"), "status col");
    assert!(text.contains("Издание"), "edition col");
}

#[test]
fn test_library_music_columns() {
    let mut state = UiState::default();
    state.active_tab = 3;
    let theme = common::make_theme();
    let items = common::make_cd_items();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Название"), "title col");
    assert!(text.contains("Артист"), "artist col");
    assert!(text.contains("Тип"), "type col");
}

// ── Items visible ──

#[test]
fn test_library_movie_items_visible() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let items = common::make_movie_items();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("2 записей"), "record count");
    assert!(text.contains("Начало"), "first title");
    assert!(text.contains("2010"), "year");
    assert!(text.contains("Blu-ray"), "edition");
    assert!(text.contains("Матрица"), "second title");
    assert!(text.contains("1999"), "second year");
}

#[test]
fn test_library_cd_items_visible() {
    let mut state = UiState::default();
    state.active_tab = 3;
    let theme = common::make_theme();
    let items = common::make_cd_items();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Random Access Memories"), "CD title");
    assert!(text.contains("Daft Punk"), "artist");
    assert!(text.contains("LP"), "album type");
}

// ── Status bar ──

#[test]
fn test_library_status_bar_movies() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("q:выход"), "quit hint");
    assert!(text.contains("a:добавить"), "add hint");
    assert!(text.contains("/:поиск"), "search hint");
    assert!(text.contains("?:справка"), "help hint");
    assert!(text.contains("f:фильтр"), "filter hint");
    assert!(text.contains("Enter:детали"), "detail hint");
}

#[test]
fn test_library_status_bar_music_no_filter() {
    let mut state = UiState::default();
    state.active_tab = 3;
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(!text.contains("f:фильтр"), "music has no filter");
    assert!(text.contains("q:выход"), "quit hint");
}

#[test]
fn test_library_status_bar_filter_label() {
    let mut state = UiState::default();
    state.status_filter = "in_progress".into();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("смотрю"), "filter label смотрю");

    state.status_filter = "done".into();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("готово"), "filter label готово");
}

// ── Search active ──

#[test]
fn test_library_search_active() {
    let mut state = UiState::default();
    state.search_active = true;
    state.search_query = "Matrix".into();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("поиск:"), "search indicator");
    assert!(text.contains("Matrix"), "search query");
    assert!(text.contains("Enter: применить"), "confirm hint");
    assert!(text.contains("Esc: отмена"), "cancel hint");
}

// ── Many items + scroll ──

#[test]
fn test_library_many_items() {
    let mut items = Vec::new();
    for i in 0..50 {
        items.push(ListItem {
            id: format!("id-{}", i),
            title: format!("Фильм №{}", i + 1),
            year: Some(2000 + (i % 25) as i32),
            status: "planned".into(),
            rating: None,
            edition: Some("DVD".into()),
            artist: None,
            album_type: None,
            platform: None,
            book_author: None,
        });
    }
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("50 записей"), "50 records");
    assert!(text.contains("Фильм №1"), "first item");
    assert!(!text.contains("Нет записей"), "not empty");
}

#[test]
fn test_library_scrolled() {
    let mut items = Vec::new();
    for i in 0..30 {
        items.push(ListItem {
            id: format!("id-{}", i),
            title: format!("Item {}", i),
            year: None,
            status: "planned".into(),
            rating: None,
            edition: None,
            artist: None,
            album_type: None,
            platform: None,
            book_author: None,
        });
    }
    let mut state = UiState::default();
    state.selected = 29;
    state.scroll = 10;
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Item "), "items should be visible");
    assert!(text.contains("30 записей"), "correct count");
}

// ═══════════════════════════════════════════════════════════════════
// Book library
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_library_empty_books() {
    let mut state = UiState::default();
    state.active_tab = 1;
    let theme = common::make_theme();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &Vec::new(),
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Нет записей"), "empty hint");
    assert!(text.contains("📖"), "book tab emoji");
}

#[test]
fn test_library_book_columns() {
    let mut state = UiState::default();
    state.active_tab = 1;
    let theme = common::make_theme();
    let items = common::make_book_items();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("Название"), "title col");
    assert!(text.contains("Год"), "year col");
    assert!(text.contains("Автор"), "author col");
    assert!(text.contains("Статус"), "status col");
}

#[test]
fn test_library_book_items_visible() {
    let mut state = UiState::default();
    state.active_tab = 1;
    let theme = common::make_theme();
    let items = common::make_book_items();
    let text = common::draw(|f| {
        library::render(
            f,
            &mut state,
            &items,
            &theme,
            f.area(),
            &common::make_config(),
        )
    });
    assert!(text.contains("2 записей"), "record count");
    assert!(text.contains("Мастер и Маргарита"), "first title");
    assert!(text.contains("1966"), "first year");
    assert!(text.contains("Михаил Булгаков"), "first author");
    assert!(text.contains("Преступление и наказание"), "second title");
    assert!(text.contains("Фёдор"), "second author (truncated in table)");
}
