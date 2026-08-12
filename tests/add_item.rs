mod common;

use shelfie_tui::tui::{
    screens::add_item,
    state::{AddResult, UiState},
};

fn make_many_results(n: usize) -> Vec<AddResult> {
    (0..n)
        .map(|i| AddResult {
            title: format!("Item {}", i),
            year: Some(format!("{}", 2000 + (i % 50) as i32)),
            url: format!("https://example.com/{}", i),
            original_title: None,
            country: None,
        })
        .collect()
}

#[test]
fn test_add_screen_empty() {
    let mut state = UiState::default();
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Поиск"), "add title");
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
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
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
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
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
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Поиск"), "searching indicator");
}

#[test]
fn test_add_screen_no_results() {
    let mut state = UiState::default();
    state.add_query = "xyzzy_not_found".into();
    state.add_searched = true;
    state.add_results = vec![];
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Ничего не найдено"), "no results message");
}

#[test]
fn test_add_screen_edition_picker() {
    let mut state = UiState::default();
    state.add_pending = Some(shelfie_tui::tui::state::AddResult {
        title: "Начало".into(),
        year: Some("2010".into()),
        url: "https://film.ru/1".into(),
        original_title: None,
        country: None,
    });
    state.add_selected = 0;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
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
        year: Some("1999".into()),
        url: "https://film.ru/2".into(),
        original_title: None,
        country: None,
    });
    state.add_selected = 1;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("DVD"), "DVD option");
    assert!(text.contains("Blu-ray"), "Blu-ray option");
    assert!(text.contains("4K UHD"), "4K option");
}

#[test]
fn test_add_screen_with_error() {
    let mut state = UiState::default();
    state.add_pending = Some(shelfie_tui::tui::state::AddResult {
        title: "Начало".into(),
        year: Some("2010".into()),
        url: "https://film.ru/1".into(),
        original_title: None,
        country: None,
    });
    state.add_error = Some("«Начало» уже есть в библиотеке".into());
    state.add_selected = 0;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("уже есть"), "error message visible");
}

#[test]
fn test_add_screen_many_results_scrollbar() {
    let mut state = UiState::default();
    state.add_query = "test".into();
    state.add_searched = true;
    state.add_results = make_many_results(50);
    state.add_selected = 0;
    state.add_scroll = 0;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    // First items visible, last items not
    assert!(text.contains("Item 0"), "first item visible");
    assert!(!text.contains("Item 49"), "last item beyond visible window");
    // Scrollbar should appear
    assert!(
        !text.trim().lines().last().unwrap().trim().is_empty(),
        "scrollbar area non-empty"
    );
}

#[test]
fn test_add_screen_scrolled_mid_list() {
    let mut state = UiState::default();
    state.add_query = "test".into();
    state.add_searched = true;
    state.add_results = make_many_results(50);
    state.add_selected = 25;
    state.add_scroll = 20;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    // Item 20 should be visible (scroll start), item 0 should not
    assert!(text.contains("Item 20"), "scrolled-to item visible");
    assert!(!text.contains("Item 0"), "item 0 scrolled past");
}

/// When add_selected is far below add_scroll, the renderer clamp must bring it into view.
#[test]
fn test_add_screen_selection_clamp() {
    let mut state = UiState::default();
    state.add_query = "test".into();
    state.add_searched = true;
    state.add_results = make_many_results(50);
    // Simulate a state where scroll lags behind selection (the bug)
    state.add_scroll = 0;
    state.add_selected = 45;
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    // Clamp must pull scroll down so item 45 is visible
    assert!(
        text.contains("Item 45"),
        "selected item must be visible after clamp"
    );
    // Item 0 must be scrolled out of view
    assert!(!text.contains("Item 0"), "item 0 scrolled past");
}
