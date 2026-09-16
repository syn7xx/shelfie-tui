mod common;

use shelfie_tui::tui::screens::cover_picker;
use shelfie_tui::tui::state::{ClickTarget, FilePicker, UiState};

#[test]
fn test_cover_picker_renders_entries_title_and_hint() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("Закат.jpg"), b"x").unwrap();
    std::fs::create_dir(tmp.path().join("Anime")).unwrap();

    let mut state = UiState::default();
    state.file_picker = Some(FilePicker::open(tmp.path().to_path_buf()));
    let theme = common::make_theme();

    let text = common::draw(|f| {
        let area = f.area();
        let mut protocol = None;
        cover_picker::render(f, &mut state, &theme, area, &mut protocol);
    });

    assert!(text.contains("Выбор обложки"), "title shown");
    assert!(text.contains(".."), "parent row shown");
    assert!(text.contains("Закат.jpg"), "image file listed");
    assert!(text.contains("Anime/"), "directory marked with a slash");
    assert!(text.contains("нет превью"), "no picker degrades gracefully");
    assert!(
        state
            .click_regions
            .iter()
            .any(|r| matches!(r.target, ClickTarget::FilePickerRow(_))),
        "rows are clickable"
    );
}

#[test]
fn test_cover_picker_reports_unreadable_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("gone");

    let mut state = UiState::default();
    state.file_picker = Some(FilePicker::open(missing));
    let theme = common::make_theme();

    let text = common::draw(|f| {
        let area = f.area();
        let mut protocol = None;
        cover_picker::render(f, &mut state, &theme, area, &mut protocol);
    });

    assert!(text.contains("Не удалось открыть папку"), "error shown");
}
