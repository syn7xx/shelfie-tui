mod common;

use shelfie_tui::tui::{screens::add_item, state::UiState};

#[test]
fn test_add_screen_empty() {
    let state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("Добавление"), "add title");
    assert!(text.contains("▸ _"), "cursor placeholder");
    assert!(text.contains("Enter: искать"), "search hint");
    assert!(text.contains("Esc: отмена"), "cancel hint");
}

#[test]
fn test_add_screen_with_typed_query() {
    let mut state = UiState::default();
    state.add_query = "Начало".into();
    state.add_cursor = 12;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("Начало"), "typed text visible");
}

#[test]
fn test_add_screen_with_results() {
    let mut state = UiState::default();
    state.add_query = "Начало".into();
    state.add_cursor = 6;
    state.add_searched = true;
    state.add_results = common::make_add_results();
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("2010"), "first result year");
    assert!(text.contains("2009"), "second result year");
    assert!(text.contains("Enter: выбрать"), "select hint");
    assert!(text.contains("↑↓: навигация"), "nav hint");
}

#[test]
fn test_add_screen_searching() {
    let mut state = UiState::default();
    state.add_query = "Matrix".into();
    state.add_searching = true;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("Поиск"), "searching indicator");
}

#[test]
fn test_add_screen_no_results() {
    let mut state = UiState::default();
    state.add_query = "xyzzy_not_found".into();
    state.add_searched = true;
    state.add_results = vec![];
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("Ничего не найдено"), "no results message");
}

#[test]
fn test_add_screen_edition_picker() {
    let mut state = UiState::default();
    state.add_pending = Some(shelfie_tui::tui::state::AddResult {
        title: "Начало".into(),
        year: Some(2010),
        url: "https://film.ru/1".into(),
    });
    state.add_selected = 0;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("Тип издания"), "edition picker title");
    assert!(text.contains("DVD"), "DVD option");
    assert!(text.contains("Blu-ray"), "Blu-ray option");
    assert!(text.contains("4K UHD"), "4K option");
    assert!(text.contains("Начало"), "film title in picker");
}

#[test]
fn test_add_screen_edition_picker_second_selected() {
    let mut state = UiState::default();
    state.add_pending = Some(shelfie_tui::tui::state::AddResult {
        title: "Матрица".into(),
        year: Some(1999),
        url: "https://film.ru/2".into(),
    });
    state.add_selected = 1;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("DVD"), "DVD option");
    assert!(text.contains("Blu-ray"), "Blu-ray option");
    assert!(text.contains("4K UHD"), "4K option");
}

#[test]
fn test_add_screen_with_error() {
    let mut state = UiState::default();
    state.add_pending = Some(shelfie_tui::tui::state::AddResult {
        title: "Начало".into(),
        year: Some(2010),
        url: "https://film.ru/1".into(),
    });
    state.add_error = Some("«Начало» уже есть в библиотеке".into());
    state.add_selected = 0;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &state, &theme, f.area()));
    assert!(text.contains("уже есть"), "error message visible");
}
