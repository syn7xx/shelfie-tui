mod common;

use shelfie_tui::tui::{
    screens::detail,
    state::{DetailData, ItemType, UiState},
};

// ═══════════════════════════════════════════════════════════════════
// Movie detail
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_detail_movie_basic() {
    let mut state = UiState::default();
    let detail = common::make_movie_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });

    assert!(text.contains("Детали"), "detail title");
    assert!(text.contains("🎬"), "movie emoji");
    assert!(text.contains("Начало"), "title");
    assert!(text.contains("2010"), "year");
    assert!(text.contains("готово"), "status label");
    assert!(text.contains("9 / 10"), "rating");
    assert!(text.contains("Статус"), "status section header");
    assert!(text.contains("Информация"), "info section header");
    assert!(text.contains("Кристофер Нолан"), "director");
    assert!(text.contains("148 мин"), "runtime");
    assert!(text.contains("e:ред."), "edit hint");
    assert!(text.contains("s:статус"), "status hint");
    assert!(text.contains("r:рейтинг"), "rating hint");
    assert!(text.contains("d:удалить"), "delete hint");
    assert!(text.contains("Esc:назад"), "back hint");
}

#[test]
fn test_detail_movie_description() {
    let detail = common::make_movie_detail();
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("Кобб"), "description visible");
    assert!(text.contains("экстракции"), "description visible");
}

#[test]
fn test_detail_movie_edition() {
    let detail = common::make_movie_detail();
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("Blu-ray"), "edition visible");
}

#[test]
fn test_detail_movie_countries_and_genres() {
    let detail = common::make_movie_detail();
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("США"), "country");
    assert!(text.contains("фантастика"), "genre");
    assert!(text.contains("боевик"), "genre");
}

#[test]
fn test_detail_movie_status_labels() {
    let mut detail = common::make_movie_detail();
    let mut state = UiState::default();
    let theme = common::make_theme();

    let cases = [
        ("planned", "план"),
        ("in_progress", "смотрю"),
        ("done", "готово"),
        ("dropped", "брошено"),
    ];

    for (status_key, label) in &cases {
        detail.status = status_key.to_string();
        let text = common::draw(|f| {
            detail::render(
                f,
                &mut state,
                Some(&detail),
                &theme,
                f.area(),
                &mut None,
                &mut None,
            )
        });
        assert!(text.contains(label), "status: {}", label);
    }
}

#[test]
fn test_detail_movie_rating_input_mode() {
    let mut state = UiState::default();
    state.detail_rating_input = true;
    state.detail_rating_val = "7".into();
    let detail = common::make_movie_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("7"), "rating digit");
    assert!(text.contains("_"), "input cursor");
    assert!(text.contains("/10"), "rating scale");
}

#[test]
fn test_detail_movie_minimal_data() {
    let detail = DetailData {
        title: "Фильм без данных".into(),
        year: None,
        status: "planned".into(),
        rating: None,
        description: None,
        runtime: None,
        countries: String::new(),
        genres: String::new(),
        director: None,
        edition: None,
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
    };
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("Фильм без данных"), "title visible");
    assert!(text.contains("план"), "status");
    assert!(text.contains("- / 10"), "no rating");
}

// ═══════════════════════════════════════════════════════════════════
// Delete confirmation
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_detail_delete_confirmation() {
    let mut state = UiState::default();
    state.detail_delete_confirm = true;
    let detail = common::make_movie_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("Удалить"), "delete title");
    assert!(text.contains("Начало"), "item name");
    assert!(text.contains("да"), "yes option");
    assert!(text.contains("нет"), "no option");
    assert!(text.contains("y"), "y key");
    assert!(text.contains("n"), "n key");
}

#[test]
fn test_detail_delete_confirm_without_data() {
    let mut state = UiState::default();
    state.detail_delete_confirm = true;
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(f, &mut state, None, &theme, f.area(), &mut None, &mut None)
    });
    assert!(text.trim().is_empty(), "no data → empty render");
}

// ═══════════════════════════════════════════════════════════════════
// CD detail
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_detail_cd_basic() {
    let mut state = UiState::default();
    let detail = common::make_cd_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });

    assert!(text.contains("Детали"), "detail title");
    assert!(text.contains("💿"), "CD emoji");
    assert!(text.contains("Random Access Memories"), "title");
    assert!(text.contains("Daft Punk"), "artist");
    assert!(text.contains("2013"), "year");
    assert!(text.contains("LP"), "album type");
    assert!(text.contains("Columbia"), "label");
    assert!(text.contains("CD"), "format");
    assert!(text.contains("electronic"), "genre");
}

#[test]
fn test_detail_cd_no_status_section() {
    let mut state = UiState::default();
    let detail = common::make_cd_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(!text.contains("Статус"), "CD has no status section");
}

#[test]
fn test_detail_cd_no_status_hint_in_footer() {
    let mut state = UiState::default();
    let detail = common::make_cd_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(!text.contains("s:статус"), "CD footer has no status hint");
    assert!(text.contains("e:ред."), "CD has edit hint");
    assert!(text.contains("r:рейтинг"), "CD has rating hint");
    assert!(text.contains("d:удалить"), "CD has delete hint");
}

#[test]
fn test_detail_cd_label_and_format() {
    let mut state = UiState::default();
    let detail = common::make_cd_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("Лейбл: Columbia"), "label field");
    assert!(text.contains("Формат: CD"), "format field");
    assert!(text.contains("Жанры: electronic"), "genres field");
}

#[test]
fn test_detail_cd_rating() {
    let mut state = UiState::default();
    let detail = common::make_cd_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("8 / 10"), "CD rating");
}

#[test]
fn test_detail_cd_description() {
    let detail = common::make_cd_detail();
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("Daft Punk"), "CD description");
}

// ═══════════════════════════════════════════════════════════════════
// Loading state
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_detail_loading_state() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(f, &mut state, None, &theme, f.area(), &mut None, &mut None)
    });
    assert!(text.contains("Загрузка"), "loading text");
}

// ═══════════════════════════════════════════════════════════════════
// Book detail
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_detail_book_basic() {
    let mut state = UiState::default();
    let detail = common::make_book_detail();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });

    assert!(text.contains("Детали"), "detail title");
    assert!(text.contains("📖"), "book emoji");
    assert!(text.contains("Мастер и Маргарита"), "title");
    assert!(text.contains("1966"), "year");
    assert!(text.contains("Михаил Булгаков"), "author");
    assert!(text.contains("прочитано"), "status label");
    assert!(text.contains("10 / 10"), "rating");
    assert!(text.contains("Статус"), "status section header");
    assert!(text.contains("Информация"), "info section header");
    assert!(text.contains("Издательство"), "publisher label");
    assert!(text.contains("YMCA-Press"), "publisher value");
    assert!(text.contains("ISBN"), "ISBN label");
    assert!(text.contains("Страниц: 480"), "page count");
    assert!(text.contains("Жанры"), "genres label");
    assert!(text.contains("satire"), "genres value");
    assert!(text.contains("e:ред."), "edit hint");
    assert!(text.contains("s:статус"), "status hint");
    assert!(text.contains("r:рейтинг"), "rating hint");
    assert!(text.contains("d:удалить"), "delete hint");
    assert!(text.contains("Esc:назад"), "back hint");
}

#[test]
fn test_detail_book_minimal() {
    let detail = common::make_book_detail_minimal();
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("📖"), "book emoji");
    assert!(text.contains("Война и мир"), "title");
    assert!(text.contains("план"), "status label");
    assert!(!text.contains("Издательство"), "no publisher when missing");
    assert!(!text.contains("ISBN"), "no ISBN when missing");
}

#[test]
fn test_detail_game_footer_shows_edit_hint() {
    let detail = DetailData {
        title: "The Witcher 3".into(),
        year: Some(2015),
        status: "in_progress".into(),
        rating: Some(10),
        description: None,
        runtime: None,
        countries: String::new(),
        genres: String::new(),
        director: None,
        edition: None,
        item_type: ItemType::Game,
        cd_artist: None,
        cd_album_type: None,
        cd_label: None,
        cd_format: None,
        cd_genres: None,
        game_platform: Some("PC".into()),
        game_developer: Some("CD Projekt Red".into()),
        game_publisher: Some("CD Projekt".into()),
        book_author: None,
        book_publisher: None,
        book_isbn: None,
        book_pages: None,
        book_genres: None,
        has_cover: false,
    };
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| {
        detail::render(
            f,
            &mut state,
            Some(&detail),
            &theme,
            f.area(),
            &mut None,
            &mut None,
        )
    });
    assert!(text.contains("🎮"), "game emoji");
    assert!(text.contains("e:ред."), "edit hint");
    assert!(text.contains("s:статус"), "status hint");
}
