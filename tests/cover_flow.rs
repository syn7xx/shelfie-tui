mod common;

use shelfie_tui::db;
use shelfie_tui::db::models::MovieDetails;
use shelfie_tui::i18n::Message;
use shelfie_tui::items::manual;
use shelfie_tui::tui::file_picker::EntryKind;
use shelfie_tui::tui::state::{FilePicker, ItemType, ManualForm};

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

fn write_png(path: &std::path::Path) {
    image::RgbaImage::new(1, 1).save(path).unwrap();
}

fn details() -> MovieDetails {
    MovieDetails {
        item_id: String::new(),
        runtime_min: Some(120),
        countries: Some("США".into()),
        genres: None,
        edition_type: Some("Blu-ray".into()),
        director: Some("Кто-то".into()),
    }
}

/// Mirror what the browser does: open the directory, select the file, and
/// return its path.
fn browse_for_file(dir: &std::path::Path) -> String {
    let mut picker = FilePicker::open(dir.to_path_buf());
    let idx = picker
        .entries
        .iter()
        .position(|e| e.kind == EntryKind::File)
        .expect("an image file is listed");
    picker.selected = idx;
    picker
        .selected_file()
        .unwrap()
        .to_string_lossy()
        .to_string()
}

#[test]
fn test_browsed_cover_is_saved_on_create() {
    let rt = runtime();
    let (pool, _dbdir) = rt.block_on(common::setup_db());
    let pics = tempfile::tempdir().unwrap();
    let cover = pics.path().join("cover.png");
    write_png(&cover);
    let chosen = browse_for_file(pics.path());

    let mut form = ManualForm::new(ItemType::Movie, "Фильм с обложкой".into());
    form.set_value(Message::FieldCoverPath, &chosen);
    manual::save_manual(&pool, &rt, &form).unwrap();

    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    let item = rows
        .iter()
        .find(|r| r.item.title == "Фильм с обложкой")
        .expect("item created");
    let stored = rt
        .block_on(db::queries::get_cover(&pool, &item.item.id))
        .unwrap();
    assert!(stored.is_some(), "cover bytes stored from the browsed path");
}

#[test]
fn test_browsed_cover_replaces_cover_on_edit_without_new_item() {
    let rt = runtime();
    let (pool, _dbdir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Старое",
            None,
            Some(1999),
            None,
            &details(),
        ))
        .unwrap();
    let before = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap()
        .len();

    let pics = tempfile::tempdir().unwrap();
    let cover = pics.path().join("new.png");
    write_png(&cover);
    let chosen = browse_for_file(pics.path());

    let mut form = manual::load_form(&pool, &rt, &item.id).unwrap();
    form.set_value(Message::FieldCoverPath, &chosen);
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let after = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert_eq!(
        after.len(),
        before,
        "editing must not create a second record"
    );
    let stored = rt
        .block_on(db::queries::get_cover(&pool, &item.id))
        .unwrap();
    assert!(stored.is_some(), "cover replaced from the browsed path");
}
