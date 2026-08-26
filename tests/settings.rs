mod common;

use shelfie_tui::config::Config;
use shelfie_tui::tui::{screens::settings, state::UiState};

#[test]
fn test_settings_renders_title() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let config = Config::default();
    let text = common::draw(|f| settings::render(f, &mut state, &theme, f.area(), &config));
    assert!(text.contains("Настройки"), "settings title");
}

#[test]
fn test_settings_shows_sections() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let config = Config::default();
    let text = common::draw(|f| settings::render(f, &mut state, &theme, f.area(), &config));
    assert!(text.contains("Общие"), "general section");
    assert!(text.contains("Вкладки"), "tabs section");
    assert!(text.contains("Провайдеры"), "providers section");
    assert!(text.contains("Данные"), "data section");
    assert!(text.contains("О приложении"), "about section");
}

#[test]
fn test_settings_general_shows_theme_and_language() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let config = Config::default();
    let text = common::draw(|f| settings::render(f, &mut state, &theme, f.area(), &config));
    assert!(text.contains("Тема"), "theme option");
    assert!(text.contains("Язык"), "language option");
    assert!(text.contains("Tokyo Night"), "default theme value");
}

#[test]
fn test_settings_about_shows_version() {
    let theme = common::make_theme();
    let mut state = UiState {
        settings_section: 4,
        ..UiState::default()
    };
    let config = Config::default();
    let text = common::draw(|f| settings::render(f, &mut state, &theme, f.area(), &config));
    assert!(text.contains("Версия"), "version label");
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "version value");
}

#[test]
fn test_settings_shows_navigation_hints() {
    let theme = common::make_theme();
    let mut state = UiState::default();
    let config = Config::default();
    let text = common::draw(|f| settings::render(f, &mut state, &theme, f.area(), &config));
    assert!(text.contains("раздел"), "section hint");
    assert!(text.contains("опция"), "option hint");
    assert!(text.contains("изменить"), "change hint");
    assert!(text.contains("назад"), "back hint");
}

#[test]
fn test_settings_data_dialog_shows_import_options() {
    let theme = common::make_theme();
    let mut state = UiState {
        settings_section: 3,
        backup_dialog_open: true,
        backup_dialog_selected: 1,
        ..UiState::default()
    };
    let config = Config::default();
    let text = common::draw(|f| settings::render(f, &mut state, &theme, f.area(), &config));
    assert!(text.contains("Заменить"), "replace option");
    assert!(text.contains("Слить"), "merge option");
    assert!(text.contains("Отмена"), "cancel option");
}
