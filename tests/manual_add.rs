mod common;

use shelfie_tui::db;
use shelfie_tui::i18n::Message;
use shelfie_tui::items::manual::{self, ManualError};
use shelfie_tui::tui::{
    screens::add_item,
    state::{AddMode, ItemType, ManualForm, UiState},
};

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

fn manual_state(item_type: ItemType, title: &str) -> UiState {
    let mut state = UiState::default();
    state.add_mode = AddMode::Manual;
    state.manual_form = Some(ManualForm::new(item_type, title.to_string()));
    state
}

// ── Mode switching and prefill ──

#[test]
fn test_toggle_add_mode_round_trip() {
    let mut state = UiState::default();
    assert_eq!(state.add_mode, AddMode::Search);
    state.toggle_add_mode();
    assert_eq!(state.add_mode, AddMode::Manual);
    state.toggle_add_mode();
    assert_eq!(state.add_mode, AddMode::Search);
}

#[test]
fn test_manual_mode_prefills_title_from_query() {
    let mut state = UiState::default();
    state.add_query = "Начало".into();
    state.enter_add_manual();
    let form = state.manual_form.as_ref().unwrap();
    assert_eq!(form.text(Message::FieldTitle), "Начало");
}

#[test]
fn test_manual_mode_with_empty_query_has_empty_title() {
    let mut state = UiState::default();
    state.enter_add_manual();
    let form = state.manual_form.as_ref().unwrap();
    assert_eq!(form.text(Message::FieldTitle), "");
}

#[test]
fn test_open_add_screen_resets_mode_and_form() {
    let mut state = UiState::default();
    state.enter_add_manual();
    state.open_add_screen();
    assert_eq!(state.add_mode, AddMode::Search);
    assert!(state.manual_form.is_none());
}

// ── Rendering ──

#[test]
fn test_manual_form_shows_movie_fields() {
    let mut state = manual_state(ItemType::Movie, "Начало");
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Добавить вручную"), "manual title");
    assert!(text.contains("Сохранить"), "save row");
    assert!(text.contains("Режиссёр"), "director field");
    assert!(text.contains("Издание"), "edition field");
    assert!(text.contains("Путь к обложке"), "cover field");
}

#[test]
fn test_manual_form_shows_game_fields() {
    let mut state = manual_state(ItemType::Game, "Игра");
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Платформа"), "platform field");
    assert!(text.contains("Разработчик"), "developer field");
}

#[test]
fn test_game_form_has_no_legacy_fields() {
    let form = ManualForm::new(ItemType::Game, String::new());
    assert!(form.field_index(Message::FieldPlatform).is_some());
    assert!(form.field_index(Message::FieldDeveloper).is_some());
    assert!(form.field_index(Message::FieldPublisher).is_some());
    // title, original title, year, platform, developer, publisher, description, cover
    assert_eq!(
        form.fields.len(),
        8,
        "game form has no dead genre/mode fields"
    );
}

#[test]
fn test_manual_form_shows_book_fields() {
    let mut state = manual_state(ItemType::Book, "Книга");
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Автор"), "author field");
    assert!(text.contains("Страницы"), "pages field");
    assert!(text.contains("ISBN"), "isbn field");
}

#[test]
fn test_manual_form_shows_cd_fields() {
    let mut state = manual_state(ItemType::Cd, "Альбом");
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Исполнитель"), "artist field");
    assert!(text.contains("Число дисков"), "disc count field");
}

#[test]
fn test_manual_form_has_no_search_elements() {
    let mut state = manual_state(ItemType::Movie, "Начало");
    let theme = common::make_theme();
    let text = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    assert!(!text.contains("⏳"), "no searching indicator");
    assert!(!text.contains("Ничего не найдено"), "no not-found message");
}

#[test]
fn test_manual_form_focus_is_clickable() {
    let mut state = manual_state(ItemType::Movie, "Начало");
    let theme = common::make_theme();
    let _ = common::draw(|f| add_item::render(f, &mut state, &theme, f.area()));
    let has_field_target = state
        .click_regions
        .iter()
        .any(|r| matches!(r.target, shelfie_tui::tui::state::ClickTarget::FormField(_)));
    assert!(has_field_target, "form rows are clickable");
}

#[test]
fn test_form_focus_moves_to_field() {
    let mut state = manual_state(ItemType::Movie, "Начало");
    state.focus_form_field(2);
    assert_eq!(state.manual_form.as_ref().unwrap().active, 2);
}

// ── Form navigation ──

#[test]
fn test_form_field_specs_per_type() {
    let movie = ManualForm::new(ItemType::Movie, String::new());
    assert!(movie.field_index(Message::FieldEdition).is_some());
    assert!(movie.field_index(Message::FieldDirector).is_some());

    let game = ManualForm::new(ItemType::Game, String::new());
    assert!(game.field_index(Message::FieldPlatform).is_some());
    assert!(game.field_index(Message::FieldDeveloper).is_some());

    let book = ManualForm::new(ItemType::Book, String::new());
    assert!(book.field_index(Message::FieldAuthor).is_some());
    assert!(book.field_index(Message::FieldPages).is_some());

    let cd = ManualForm::new(ItemType::Cd, String::new());
    assert!(cd.field_index(Message::FieldArtist).is_some());
    assert!(cd.field_index(Message::FieldDiscCount).is_some());

    // Every type offers the cover path and the trailing save row.
    for form in [&movie, &game, &book, &cd] {
        assert!(form.field_index(Message::FieldCoverPath).is_some());
        assert_eq!(form.row_count(), form.fields.len() + 1);
    }
}

#[test]
fn test_form_navigation_and_picker_cycle() {
    let mut form = ManualForm::new(ItemType::Game, String::new());
    assert_eq!(form.active, 0);
    form.move_up();
    assert!(form.is_save_row(), "up from first wraps to save row");
    form.move_down();
    assert_eq!(form.active, 0, "down from save row wraps to first");

    form.active = form.field_index(Message::FieldPlatform).unwrap();
    let first = form
        .picker_value(Message::FieldPlatform)
        .unwrap()
        .to_string();
    form.cycle_picker();
    let second = form
        .picker_value(Message::FieldPlatform)
        .unwrap()
        .to_string();
    assert_ne!(first, second, "picker advances");
}

// ── Manual saves ──

#[test]
fn test_manual_save_movie_creates_item() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let mut form = ManualForm::new(ItemType::Movie, "Начало".into());
    form.set_value(Message::FieldYear, "2010");
    form.set_value(Message::FieldDirector, "Кристофер Нолан");

    manual::save_manual(&pool, &rt, &form).unwrap();

    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].item.title, "Начало");
    let details = rt
        .block_on(db::queries::get_movie_details(&pool, &rows[0].item.id))
        .unwrap()
        .unwrap();
    assert_eq!(details.director.as_deref(), Some("Кристофер Нолан"));
    let user = rt
        .block_on(db::queries::get_user_item(&pool, &rows[0].item.id))
        .unwrap()
        .unwrap();
    assert_eq!(user.status, "planned");
}

#[test]
fn test_manual_save_game_creates_item() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let mut form = ManualForm::new(ItemType::Game, "Ведьмак".into());
    let idx = form.field_index(Message::FieldPlatform).unwrap();
    form.fields[idx].picker_index = 4; // Xbox Series

    manual::save_manual(&pool, &rt, &form).unwrap();
    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("game"), None, None))
        .unwrap();
    assert_eq!(rows.len(), 1);
    let details = rt
        .block_on(db::queries::get_game_details(&pool, &rows[0].item.id))
        .unwrap()
        .unwrap();
    assert_eq!(details.platform.as_deref(), Some("Xbox Series"));
}

#[test]
fn test_manual_save_book_and_cd() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());

    let mut book = ManualForm::new(ItemType::Book, "Книга".into());
    book.set_value(Message::FieldAuthor, "Автор");
    manual::save_manual(&pool, &rt, &book).unwrap();

    let mut cd = ManualForm::new(ItemType::Cd, "Альбом".into());
    cd.set_value(Message::FieldArtist, "Артист");
    manual::save_manual(&pool, &rt, &cd).unwrap();

    let books = rt
        .block_on(db::queries::list_items(&pool, Some("book"), None, None))
        .unwrap();
    let cds = rt
        .block_on(db::queries::list_items(&pool, Some("cd"), None, None))
        .unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(cds.len(), 1);
}

#[test]
fn test_manual_save_rejects_duplicate() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let form = ManualForm::new(ItemType::Movie, "Начало".into());
    manual::save_manual(&pool, &rt, &form).unwrap();

    let err = manual::save_manual(&pool, &rt, &form).unwrap_err();
    assert!(matches!(err, ManualError::Duplicate { .. }));
    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert_eq!(rows.len(), 1, "duplicate not stored");
}

#[test]
fn test_manual_save_game_same_title_other_platform() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());

    let mut first = ManualForm::new(ItemType::Game, "Ведьмак".into());
    let idx = first.field_index(Message::FieldPlatform).unwrap();
    first.fields[idx].picker_index = 0; // PC
    manual::save_manual(&pool, &rt, &first).unwrap();

    let mut second = ManualForm::new(ItemType::Game, "Ведьмак".into());
    let idx = second.field_index(Message::FieldPlatform).unwrap();
    second.fields[idx].picker_index = 1; // PlayStation 5
    manual::save_manual(&pool, &rt, &second).unwrap();

    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("game"), None, None))
        .unwrap();
    assert_eq!(rows.len(), 2);
}

#[test]
fn test_manual_save_rejects_empty_title() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let form = ManualForm::new(ItemType::Movie, "   ".into());
    let err = manual::save_manual(&pool, &rt, &form).unwrap_err();
    assert_eq!(err, ManualError::EmptyTitle);
    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert!(rows.is_empty());
}

#[test]
fn test_manual_save_rejects_invalid_number() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let mut form = ManualForm::new(ItemType::Movie, "Начало".into());
    form.set_value(Message::FieldYear, "не год");
    let err = manual::save_manual(&pool, &rt, &form).unwrap_err();
    assert!(matches!(err, ManualError::InvalidNumber { .. }));
    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert!(rows.is_empty());
}

// ── Cover import ──

#[test]
fn test_manual_save_imports_cover() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());

    let img_dir = tempfile::tempdir().unwrap();
    let cover_path = img_dir.path().join("cover.png");
    image::RgbImage::new(2, 2).save(&cover_path).unwrap();

    let mut form = ManualForm::new(ItemType::Movie, "Начало".into());
    form.set_value(Message::FieldCoverPath, cover_path.to_str().unwrap());
    manual::save_manual(&pool, &rt, &form).unwrap();

    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    let cover = rt
        .block_on(db::queries::get_cover(&pool, &rows[0].item.id))
        .unwrap();
    assert!(cover.is_some(), "cover blob stored");
}

#[test]
fn test_manual_save_rejects_missing_cover() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let mut form = ManualForm::new(ItemType::Movie, "Начало".into());
    form.set_value(Message::FieldCoverPath, "/no/such/file.png");
    let err = manual::save_manual(&pool, &rt, &form).unwrap_err();
    assert!(matches!(err, ManualError::CoverRead(_)));
}

#[test]
fn test_manual_save_rejects_non_image_cover() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("not_image.txt");
    std::fs::write(&path, b"hello").unwrap();

    let mut form = ManualForm::new(ItemType::Movie, "Начало".into());
    form.set_value(Message::FieldCoverPath, path.to_str().unwrap());
    let err = manual::save_manual(&pool, &rt, &form).unwrap_err();
    assert!(matches!(err, ManualError::CoverImage(_)));
}
