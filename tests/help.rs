mod common;

use shelfie_tui::tui::{screens::help, state::UiState};

#[test]
fn test_help_renders_title() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let text = common::draw(|f| help::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Справка"), "help title");
}

#[test]
fn test_help_shows_all_sections() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let text = common::draw(|f| help::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Навигация"), "nav section");
    assert!(text.contains("Действия"), "actions section");
    assert!(text.contains("Поиск и фильтр"), "search section");
    assert!(text.contains("Система"), "system section");
    assert!(text.contains("Настройки"), "settings section");
}

#[test]
fn test_help_contains_keybindings() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let text = common::draw(|f| help::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("↓"), "down arrow");
    assert!(text.contains("↑"), "up arrow");
    assert!(text.contains("← / →"), "tab keys");
    assert!(text.contains("добавить"), "add help");
    assert!(text.contains("удалить"), "delete help");
    assert!(text.contains("рейтинг"), "rating help");
    assert!(text.contains("статус"), "status help");
    assert!(text.contains("тема"), "theme help");
    assert!(text.contains("выход"), "quit help");
}

#[test]
fn test_help_has_close_hint() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let text = common::draw(|f| help::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Esc"), "escape hint");
    assert!(text.contains("закрыть"), "close hint");
}
