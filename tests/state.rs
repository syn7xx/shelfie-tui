mod common;

use std::str::FromStr;

use shelfie_tui::tui::{
    state::{self, ActiveScreen, ItemType, UiState},
    theme::ThemeName,
};

// ═══════════════════════════════════════════════════════════════════
// latin_key — Cyrillic → Latin mapping
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_latin_key_lowercase() {
    assert_eq!(state::latin_key('й'), Some('q'));
    assert_eq!(state::latin_key('ф'), Some('a'));
    assert_eq!(state::latin_key('ы'), Some('s'));
    assert_eq!(state::latin_key('в'), Some('d'));
    assert_eq!(state::latin_key('к'), Some('r'));
    assert_eq!(state::latin_key('р'), Some('h'));
    assert_eq!(state::latin_key('о'), Some('j'));
    assert_eq!(state::latin_key('л'), Some('k'));
    assert_eq!(state::latin_key('д'), Some('l'));
    assert_eq!(state::latin_key('я'), Some('z'));
    assert_eq!(state::latin_key('ч'), Some('x'));
    assert_eq!(state::latin_key('с'), Some('c'));
    assert_eq!(state::latin_key('м'), Some('v'));
    assert_eq!(state::latin_key('и'), Some('b'));
    assert_eq!(state::latin_key('т'), Some('n'));
    assert_eq!(state::latin_key('ь'), Some('m'));
    assert_eq!(state::latin_key('ц'), Some('w'));
    assert_eq!(state::latin_key('у'), Some('e'));
    assert_eq!(state::latin_key('е'), Some('t'));
    assert_eq!(state::latin_key('н'), Some('y'));
    assert_eq!(state::latin_key('г'), Some('u'));
    assert_eq!(state::latin_key('ш'), Some('i'));
    assert_eq!(state::latin_key('щ'), Some('o'));
    assert_eq!(state::latin_key('з'), Some('p'));
    assert_eq!(state::latin_key('п'), Some('g'));
}

#[test]
fn test_latin_key_uppercase() {
    assert_eq!(state::latin_key('Й'), Some('Q'));
    assert_eq!(state::latin_key('Ф'), Some('A'));
    assert_eq!(state::latin_key('Р'), Some('H'));
}

#[test]
fn test_latin_key_non_cyrillic() {
    assert_eq!(state::latin_key('q'), None);
    assert_eq!(state::latin_key('a'), None);
    assert_eq!(state::latin_key('1'), None);
    assert_eq!(state::latin_key('?'), None);
}

// ═══════════════════════════════════════════════════════════════════
// status_label
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_status_label() {
    // Movie
    assert_eq!(state::status_label(ItemType::Movie, "planned"), "план");
    assert_eq!(
        state::status_label(ItemType::Movie, "in_progress"),
        "смотрю"
    );
    assert_eq!(state::status_label(ItemType::Movie, "done"), "готово");
    assert_eq!(state::status_label(ItemType::Movie, "dropped"), "брошено");
    assert_eq!(state::status_label(ItemType::Movie, "unknown"), "unknown");
    // Book
    assert_eq!(state::status_label(ItemType::Book, "in_progress"), "читаю");
    assert_eq!(state::status_label(ItemType::Book, "done"), "прочитано");
    // Game
    assert_eq!(state::status_label(ItemType::Game, "in_progress"), "играю");
    assert_eq!(state::status_label(ItemType::Game, "done"), "пройдено");
}

// ═══════════════════════════════════════════════════════════════════
// ThemeName
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_theme_next_cycles() {
    let t = ThemeName::TokyoNight;
    assert_eq!(t.next(), ThemeName::Catppuccin);
    assert_eq!(t.next().next(), ThemeName::Dracula);
    assert_eq!(t.next().next().next(), ThemeName::TokyoNight);
}

#[test]
fn test_theme_from_str() {
    assert_eq!(
        ThemeName::from_str("tokyo-night"),
        Ok(ThemeName::TokyoNight)
    );
    assert_eq!(ThemeName::from_str("catppuccin"), Ok(ThemeName::Catppuccin));
    assert_eq!(ThemeName::from_str("dracula"), Ok(ThemeName::Dracula));
    assert_eq!(ThemeName::from_str("unknown"), Ok(ThemeName::TokyoNight));
}

// ═══════════════════════════════════════════════════════════════════
// Tab names & item types
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_tab_names() {
    assert_eq!(state::TAB_NAMES[0], "Фильмы");
    assert_eq!(state::TAB_NAMES[1], "Книги");
    assert_eq!(state::TAB_NAMES[2], "Игры");
    assert_eq!(state::TAB_NAMES[3], "Музыка");
}

#[test]
fn test_item_types_match_tabs() {
    assert_eq!(state::ITEM_TYPES[0], ItemType::Movie);
    assert_eq!(state::ITEM_TYPES[1], ItemType::Book);
    assert_eq!(state::ITEM_TYPES[2], ItemType::Game);
    assert_eq!(state::ITEM_TYPES[3], ItemType::Cd);
}

// ═══════════════════════════════════════════════════════════════════
// Status filters & UiState defaults
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_status_filters_and_labels() {
    assert_eq!(
        state::STATUS_FILTERS,
        ["all", "planned", "in_progress", "done", "dropped"]
    );
    // Movie
    assert_eq!(
        state::status_filter_labels(ItemType::Movie),
        ["все", "план", "смотрю", "готово", "брошено"]
    );
    // Book
    assert_eq!(
        state::status_filter_labels(ItemType::Book),
        ["все", "план", "читаю", "прочитано", "брошено"]
    );
    // Game
    assert_eq!(
        state::status_filter_labels(ItemType::Game),
        ["все", "план", "играю", "пройдено", "брошено"]
    );
}

#[test]
fn test_ui_state_default() {
    let s = UiState::default();
    assert_eq!(s.active_tab, 0);
    assert_eq!(s.status_filter, "all");
    assert_eq!(s.selected, 0);
    assert!(matches!(s.screen, ActiveScreen::Library));
    assert!(s.add_results.is_empty());
    assert!(s.add_query.is_empty());
    assert!(!s.search_active);
    assert!(s.detail_id.is_empty());
}

#[test]
fn test_is_detailed_book() {
    assert!(
        ItemType::Book.is_detailed(),
        "books should be detailed (cover + status)"
    );
    assert!(ItemType::Movie.is_detailed(), "movies should be detailed");
    assert!(ItemType::Cd.is_detailed(), "CDs should be detailed");
    assert!(ItemType::Game.is_detailed(), "games should be detailed");
}
