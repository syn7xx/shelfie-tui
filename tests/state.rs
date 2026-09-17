mod common;

use std::str::FromStr;

use shelfie_tui::i18n::{self, Locale, Message};
use shelfie_tui::tui::{
    file_picker::EntryKind,
    state::{self, ActiveScreen, FieldKind, FilePicker, ItemType, ManualForm, UiState},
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
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Movie, "planned"),
        "план"
    );
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Movie, "in_progress"),
        "смотрю"
    );
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Movie, "done"),
        "готово"
    );
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Movie, "dropped"),
        "брошено"
    );
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Movie, "unknown"),
        "unknown"
    );
    // Book
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Book, "in_progress"),
        "читаю"
    );
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Book, "done"),
        "прочитано"
    );
    // Game
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Game, "in_progress"),
        "играю"
    );
    assert_eq!(
        i18n::status_label(Locale::Ru, ItemType::Game, "done"),
        "пройдено"
    );
    // English
    assert_eq!(
        i18n::status_label(Locale::En, ItemType::Game, "done"),
        "completed"
    );
}

// ═══════════════════════════════════════════════════════════════════
// Locale & translation table
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_locale_roundtrip() {
    assert_eq!(Locale::from_str("en").unwrap(), Locale::En);
    assert_eq!(Locale::from_str("ru").unwrap(), Locale::Ru);
    assert!(Locale::from_str("de").is_err());
    assert_eq!(Locale::Ru.next(), Locale::En);
    assert_eq!(Locale::En.next(), Locale::Ru);
}

#[test]
fn test_translation_table() {
    assert_eq!(i18n::t(Locale::Ru, i18n::Message::SectionGeneral), "Общие");
    assert_eq!(
        i18n::t(Locale::En, i18n::Message::SectionGeneral),
        "General"
    );
    assert_eq!(i18n::t(Locale::Ru, i18n::Message::OptionTheme), "Тема");
    assert_eq!(i18n::t(Locale::En, i18n::Message::OptionTheme), "Theme");

    // Cover file browser strings exist in both locales.
    for msg in [
        i18n::Message::PickerTitle,
        i18n::Message::PickerEmpty,
        i18n::Message::PickerErrRead,
        i18n::Message::PickerHint,
        i18n::Message::PickerNoPreview,
        i18n::Message::PickerPreviewHint,
    ] {
        assert!(!i18n::t(Locale::Ru, msg).is_empty(), "ru {msg:?}");
        assert!(!i18n::t(Locale::En, msg).is_empty(), "en {msg:?}");
    }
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
    assert_eq!(i18n::item_label(Locale::Ru, ItemType::Movie), "Фильмы");
    assert_eq!(i18n::item_label(Locale::Ru, ItemType::Book), "Книги");
    assert_eq!(i18n::item_label(Locale::Ru, ItemType::Game), "Игры");
    assert_eq!(i18n::item_label(Locale::Ru, ItemType::Cd), "Музыка");
    // English labels
    assert_eq!(i18n::item_label(Locale::En, ItemType::Movie), "Movies");
    assert_eq!(i18n::item_label(Locale::En, ItemType::Cd), "Music");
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
        i18n::status_filter_labels(Locale::Ru, ItemType::Movie),
        ["все", "план", "смотрю", "готово", "брошено"]
    );
    // Book
    assert_eq!(
        i18n::status_filter_labels(Locale::Ru, ItemType::Book),
        ["все", "план", "читаю", "прочитано", "брошено"]
    );
    // Game
    assert_eq!(
        i18n::status_filter_labels(Locale::Ru, ItemType::Game),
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

// ═══════════════════════════════════════════════════════════════════
// ManualForm — editor state
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_new_form_is_clean_and_has_multiline_description() {
    let form = ManualForm::new(ItemType::Movie, String::new());
    assert!(!form.dirty);
    assert!(form.error_field.is_none());
    let desc = form.field_index(Message::FieldDescription).unwrap();
    assert_eq!(form.fields[desc].kind, FieldKind::Description);
    assert!(form.fields[desc].is_multiline());
}

#[test]
fn test_editing_marks_dirty_and_clears_error() {
    let mut form = ManualForm::new(ItemType::Movie, String::new());
    let title = form.field_index(Message::FieldTitle).unwrap();
    form.active = title;
    form.set_error_field(title);
    form.begin_edit();
    form.insert_char('X');
    assert_eq!(form.text(Message::FieldTitle), "X");
    assert!(form.dirty);
    assert!(form.error_field.is_none());
}

#[test]
fn test_backspace_and_movement_on_unicode() {
    let mut form = ManualForm::new(ItemType::Movie, "аб".into());
    let title = form.field_index(Message::FieldTitle).unwrap();
    form.active = title;
    form.begin_edit();
    assert_eq!(form.cursor, 4);
    form.backspace();
    assert_eq!(form.text(Message::FieldTitle), "а");
    form.cursor_home();
    assert_eq!(form.cursor, 0);
    form.cursor_right();
    assert_eq!(form.cursor, 2);
}

#[test]
fn test_newline_in_multiline_description() {
    let mut form = ManualForm::new(ItemType::Movie, String::new());
    let desc = form.field_index(Message::FieldDescription).unwrap();
    form.active = desc;
    form.begin_edit();
    form.insert_newline();
    form.insert_char('a');
    assert_eq!(form.text(Message::FieldDescription), "\na");
}

#[test]
fn test_picker_cycle_marks_dirty_and_wraps() {
    let mut form = ManualForm::new(ItemType::Movie, String::new());
    let edition = form.field_index(Message::FieldEdition).unwrap();
    form.active = edition;
    form.cycle_picker_back();
    assert_eq!(form.picker_value(Message::FieldEdition), Some("4K UHD"));
    assert!(form.dirty);
}

// ═══════════════════════════════════════════════════════════════════
// ManualForm / FilePicker editor tests
// ═══════════════════════════════════════════════════════════════════

fn touch(dir: &std::path::Path, name: &str) {
    std::fs::write(dir.join(name), b"x").unwrap();
}

#[test]
fn test_cover_field_uses_cover_path_kind() {
    let form = ManualForm::new(ItemType::Movie, String::new());
    let cover = form.field_index(Message::FieldCoverPath).unwrap();
    assert_eq!(form.fields[cover].kind, FieldKind::CoverPath);
    let title = form.field_index(Message::FieldTitle).unwrap();
    assert_eq!(form.fields[title].kind, FieldKind::Text);
}

#[test]
fn test_picker_move_wraps_and_scrolls() {
    let tmp = tempfile::tempdir().unwrap();
    for i in 0..5 {
        touch(&tmp.path().to_path_buf(), &format!("f{i}.png"));
    }
    let mut picker = FilePicker::open(tmp.path().to_path_buf());
    // `..` plus 5 files.
    assert_eq!(picker.entries.len(), 6);

    picker.move_by(1, 3);
    assert_eq!(picker.selected, 1);
    picker.move_by(4, 3);
    assert_eq!(picker.selected, 5);
    assert_eq!(picker.scroll, 3);
    picker.move_by(1, 3);
    assert_eq!(picker.selected, 0);
    assert_eq!(picker.scroll, 0);
    picker.move_by(-1, 3);
    assert_eq!(picker.selected, 5);
}

#[test]
fn test_picker_enters_directory_and_goes_up() {
    let tmp = tempfile::tempdir().unwrap();
    let sub = tmp.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    touch(&sub, "cover.png");

    let mut picker = FilePicker::open(tmp.path().to_path_buf());
    let dir_index = picker
        .entries
        .iter()
        .position(|e| e.kind == EntryKind::Dir)
        .unwrap();
    picker.selected = dir_index;
    assert!(picker.enter_selected_dir());
    assert_eq!(picker.dir, sub);
    assert!(picker.entries.iter().any(|e| e.name == "cover.png"));

    assert!(picker.go_up());
    assert_eq!(picker.dir, tmp.path());
}

#[test]
fn test_picker_selected_file_only_for_files() {
    let tmp = tempfile::tempdir().unwrap();
    touch(&tmp.path().to_path_buf(), "cover.png");
    let mut picker = FilePicker::open(tmp.path().to_path_buf());
    // First row is `..`, not a file.
    assert!(picker.selected_file().is_none());
    let file_index = picker
        .entries
        .iter()
        .position(|e| e.kind == EntryKind::File)
        .unwrap();
    picker.selected = file_index;
    assert!(picker.selected_file().is_some());
    assert!(picker.preview_target().is_some());
    assert!(!picker.enter_selected_dir());
}

#[test]
fn test_picker_toggle_hidden_reloads() {
    let tmp = tempfile::tempdir().unwrap();
    touch(&tmp.path().to_path_buf(), ".secret.png");
    touch(&tmp.path().to_path_buf(), "open.png");
    let mut picker = FilePicker::open(tmp.path().to_path_buf());
    assert!(!picker.entries.iter().any(|e| e.name == ".secret.png"));
    picker.toggle_hidden();
    assert!(picker.show_hidden);
    assert!(picker.entries.iter().any(|e| e.name == ".secret.png"));
}

#[test]
fn test_picker_reports_unreadable_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("nope");
    let picker = FilePicker::open(missing);
    assert!(picker.entries.is_empty());
    assert!(picker.error.is_some());
}

#[test]
fn test_picker_preview_is_opt_in_and_reset_on_navigation() {
    let tmp = tempfile::tempdir().unwrap();
    touch(&tmp.path().to_path_buf(), "a.png");
    touch(&tmp.path().to_path_buf(), "b.png");
    let mut picker = FilePicker::open(tmp.path().to_path_buf());

    assert!(!picker.show_preview, "preview starts off");
    picker.toggle_preview();
    assert!(picker.show_preview);

    picker.move_by(1, 3);
    assert!(
        !picker.show_preview,
        "navigation clears the preview request"
    );

    picker.toggle_preview();
    picker.toggle_hidden();
    assert!(!picker.show_preview, "hidden toggle clears the preview");
}
