use crossterm::event::KeyCode;
use shelfie_tui::app::AppState;
use shelfie_tui::config::Config;
use shelfie_tui::db::models::MovieDetails;
use shelfie_tui::i18n::Message;
use shelfie_tui::tui::state::{
    ActiveScreen, AddMode, ClickTarget, FieldKind, ItemType, ManualForm,
};

mod tests {
    use super::*;
    use shelfie_tui::config::Config;
    use shelfie_tui::db::models::MovieDetails;
    use shelfie_tui::i18n::Message;
    use shelfie_tui::tui::state::{ItemType, ManualForm};

    fn test_app() -> (AppState, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let path = dir.path().join("test.db");
        let path = path.to_str().unwrap().to_string();
        let pool = rt.block_on(shelfie_tui::db::init(&path)).unwrap();
        let app = AppState::new(
            pool,
            rt,
            dir.path().to_string_lossy().to_string(),
            Config::default(),
        );
        (app, dir)
    }

    fn seed_movie(app: &AppState) -> String {
        let pool = app.db.clone();
        app.rt.block_on(async {
            shelfie_tui::db::queries::create_movie(
                &pool,
                "Начало",
                Some("Inception"),
                Some(2010),
                Some("Описание"),
                &MovieDetails {
                    item_id: String::new(),
                    runtime_min: Some(148),
                    countries: Some("США".into()),
                    genres: Some("фантастика".into()),
                    edition_type: Some("Blu-ray".into()),
                    director: Some("Кристофер Нолан".into()),
                },
            )
            .await
            .unwrap()
            .id
        })
    }

    #[test]
    fn test_begin_edit_item_opens_prefilled_form() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id.clone();
        app.begin_edit_item();

        assert_eq!(app.ui.screen, ActiveScreen::EditItem);
        let form = app.ui.manual_form.as_ref().unwrap();
        assert_eq!(form.context.item_id(), Some(id.as_str()));
        assert_eq!(form.item_type, ItemType::Movie);
        assert_eq!(form.text(Message::FieldTitle), "Начало");
        assert_eq!(form.text(Message::FieldDirector), "Кристофер Нолан");
    }

    #[test]
    fn test_edit_screen_text_input_does_not_leak() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();

        // Enter on the title row starts editing it.
        app.input_edit(KeyCode::Enter);
        assert!(app.ui.manual_form.as_ref().unwrap().editing);

        app.input_edit(KeyCode::Char('q'));
        assert_eq!(
            app.ui.screen,
            ActiveScreen::EditItem,
            "'q' must not leave the edit screen"
        );
        assert!(app.running, "'q' must not quit the app");
        assert!(
            app.ui
                .manual_form
                .as_ref()
                .unwrap()
                .text(Message::FieldTitle)
                .ends_with('q')
        );
    }

    #[test]
    fn test_tab_is_noop_on_edit_screen() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        let before = app.ui.add_mode;

        app.input_edit(KeyCode::Tab);
        assert_eq!(app.ui.screen, ActiveScreen::EditItem);
        assert_eq!(app.ui.add_mode, before);
    }

    #[test]
    fn test_esc_during_field_edit_stops_editing() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        app.input_edit(KeyCode::Enter);
        assert!(app.ui.manual_form.as_ref().unwrap().editing);

        app.input_edit(KeyCode::Esc);
        assert!(!app.ui.manual_form.as_ref().unwrap().editing);
        assert_eq!(app.ui.screen, ActiveScreen::EditItem);
    }

    #[test]
    fn test_esc_cancels_edit_without_saving() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id.clone();
        app.begin_edit_item();
        app.ui
            .manual_form
            .as_mut()
            .unwrap()
            .set_value(Message::FieldTitle, "Изменено");

        app.input_edit(KeyCode::Esc);
        assert_eq!(app.ui.screen, ActiveScreen::Detail);
        assert!(app.ui.manual_form.is_none());

        let pool = app.db.clone();
        let item = app
            .rt
            .block_on(shelfie_tui::db::queries::get_item(&pool, &id))
            .unwrap()
            .unwrap();
        assert_eq!(item.title, "Начало", "nothing written to the database");
    }

    #[test]
    fn test_edit_mouse_click_focuses_field() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();

        app.input_form_mouse(Some(ClickTarget::FormField(2)));
        assert_eq!(app.ui.manual_form.as_ref().unwrap().active, 2);
    }

    #[test]
    fn test_submit_edit_returns_to_detail_with_new_values() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id.clone();
        app.begin_edit_item();
        app.ui
            .manual_form
            .as_mut()
            .unwrap()
            .set_value(Message::FieldTitle, "Новое имя");

        app.submit_manual_form();

        assert_eq!(app.ui.screen, ActiveScreen::Detail);
        assert!(app.ui.manual_form.is_none());
        assert!(app.needs_load, "library reload requested");
        assert_eq!(app.ui.detail_id, id);
        assert_eq!(
            app.detail_data.as_ref().unwrap().title,
            "Новое имя",
            "detail data refreshed"
        );
        assert!(app.notification.is_some(), "user notified");
    }

    #[test]
    fn test_submit_create_still_returns_to_library() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "Новый фильм".into()));

        app.submit_manual_form();

        assert_eq!(app.ui.screen, ActiveScreen::Library);
        assert!(app.ui.manual_form.is_none());
        assert!(app.needs_load);
    }

    #[test]
    fn test_submit_edit_error_keeps_form_open() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id.clone();
        app.begin_edit_item();
        app.ui
            .manual_form
            .as_mut()
            .unwrap()
            .set_value(Message::FieldTitle, "   ");

        app.submit_manual_form();

        assert_eq!(app.ui.screen, ActiveScreen::EditItem);
        assert!(app.ui.manual_form.is_some(), "form stays open");
        assert!(app.ui.add_error.is_some(), "error shown");

        let pool = app.db.clone();
        let item = app
            .rt
            .block_on(shelfie_tui::db::queries::get_item(&pool, &id))
            .unwrap()
            .unwrap();
        assert_eq!(item.title, "Начало", "record untouched");
    }

    #[test]
    fn test_e_is_ignored_during_rating_input() {
        let (mut app, _dir) = test_app();
        app.ui.screen = ActiveScreen::Detail;
        app.ui.detail_id = seed_movie(&app);
        app.ui.detail_rating_input = true;

        app.input_detail(KeyCode::Char('e'));
        assert_eq!(app.ui.screen, ActiveScreen::Detail);
        assert!(app.ui.manual_form.is_none());
    }

    #[test]
    fn test_e_is_ignored_during_delete_confirmation() {
        let (mut app, _dir) = test_app();
        app.ui.screen = ActiveScreen::Detail;
        app.ui.detail_id = seed_movie(&app);
        app.ui.detail_delete_confirm = true;

        app.input_detail(KeyCode::Char('e'));
        assert_eq!(app.ui.screen, ActiveScreen::Detail);
        assert!(app.ui.manual_form.is_none());
    }

    fn focus_cover_field(app: &mut AppState) {
        let cover = app
            .ui
            .manual_form
            .as_ref()
            .unwrap()
            .field_index(Message::FieldCoverPath)
            .unwrap();
        let form = app.ui.manual_form.as_mut().unwrap();
        form.active = cover;
        form.editing = false;
    }

    #[test]
    fn test_enter_on_cover_field_opens_browser_without_editing() {
        let (mut app, dir) = test_app();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);

        app.input_edit(KeyCode::Enter);

        assert!(app.ui.file_picker.is_some(), "browser opens");
        assert!(
            !app.ui.manual_form.as_ref().unwrap().editing,
            "cover field never enters text editing"
        );
        assert_eq!(app.ui.file_picker.as_ref().unwrap().dir, dir.path());
    }

    #[test]
    fn test_cancel_cover_browser_keeps_field_and_screen() {
        let (mut app, dir) = test_app();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.ui
            .manual_form
            .as_mut()
            .unwrap()
            .set_value(Message::FieldCoverPath, "/keep/this.png");

        app.input_edit(KeyCode::Enter);
        app.input_cover_picker(KeyCode::Esc);

        assert!(app.ui.file_picker.is_none());
        assert_eq!(app.ui.screen, ActiveScreen::EditItem);
        assert_eq!(
            app.ui
                .manual_form
                .as_ref()
                .unwrap()
                .text(Message::FieldCoverPath),
            "/keep/this.png"
        );
    }

    #[test]
    fn test_selecting_cover_fills_field_and_remembers_dir() {
        let (mut app, dir) = test_app();
        let root = dir.path().join("pics");
        let sub = root.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("cover.png"), b"x").unwrap();
        app.config.cover_dir = root.to_string_lossy().to_string();

        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);

        // entries in root: "..", "sub"; select and enter the directory.
        app.input_cover_picker(KeyCode::Down);
        app.input_cover_picker(KeyCode::Enter);
        assert_eq!(app.ui.file_picker.as_ref().unwrap().dir, sub);

        // entries in sub: "..", "cover.png"; select the file.
        app.input_cover_picker(KeyCode::Down);
        app.input_cover_picker(KeyCode::Enter);

        assert!(
            app.ui.file_picker.is_none(),
            "browser closes after choosing"
        );
        let chosen = app
            .ui
            .manual_form
            .as_ref()
            .unwrap()
            .text(Message::FieldCoverPath)
            .to_string();
        assert_eq!(
            std::path::Path::new(&chosen),
            sub.join("cover.png"),
            "field filled: {chosen}"
        );
        assert_eq!(app.config.cover_dir, sub.to_string_lossy().to_string());
    }

    #[test]
    fn test_clicking_cover_file_row_chooses_it() {
        let (mut app, dir) = test_app();
        std::fs::write(dir.path().join("m.png"), b"x").unwrap();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);

        let file_idx = app
            .ui
            .file_picker
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| e.name == "m.png")
            .unwrap();
        app.input_cover_picker_mouse(Some(ClickTarget::FilePickerRow(file_idx)));

        assert!(app.ui.file_picker.is_none());
        assert!(
            app.ui
                .manual_form
                .as_ref()
                .unwrap()
                .text(Message::FieldCoverPath)
                .ends_with("m.png")
        );
    }

    #[test]
    fn test_backspace_in_browser_moves_to_parent() {
        let (mut app, dir) = test_app();
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        app.config.cover_dir = sub.to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);
        assert_eq!(app.ui.file_picker.as_ref().unwrap().dir, sub);

        app.input_cover_picker(KeyCode::Backspace);
        assert_eq!(app.ui.file_picker.as_ref().unwrap().dir, dir.path());
    }

    #[test]
    fn test_dot_in_browser_toggles_hidden() {
        let (mut app, dir) = test_app();
        std::fs::write(dir.path().join(".secret.png"), b"x").unwrap();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);
        assert!(
            !app.ui
                .file_picker
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .any(|e| e.name == ".secret.png")
        );

        app.input_cover_picker(KeyCode::Char('.'));
        assert!(app.ui.file_picker.as_ref().unwrap().show_hidden);
        assert!(
            app.ui
                .file_picker
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .any(|e| e.name == ".secret.png")
        );
    }

    #[test]
    fn test_clicking_dir_row_enters_it() {
        let (mut app, dir) = test_app();
        let sub = dir.path().join("Anime");
        std::fs::create_dir(&sub).unwrap();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);

        let dir_idx = app
            .ui
            .file_picker
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| e.name == "Anime")
            .unwrap();
        app.input_cover_picker_mouse(Some(ClickTarget::FilePickerRow(dir_idx)));

        assert_eq!(app.ui.file_picker.as_ref().unwrap().dir, sub);
    }

    #[test]
    fn test_space_in_browser_toggles_preview_request() {
        let (mut app, dir) = test_app();
        std::fs::write(dir.path().join("c.png"), b"x").unwrap();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);

        assert!(!app.ui.file_picker.as_ref().unwrap().show_preview);
        app.input_cover_picker(KeyCode::Char(' '));
        assert!(app.ui.file_picker.as_ref().unwrap().show_preview);
        app.input_cover_picker(KeyCode::Down);
        assert!(
            !app.ui.file_picker.as_ref().unwrap().show_preview,
            "moving clears the preview request"
        );
    }

    #[test]
    fn test_preview_decoded_only_on_request() {
        let (mut app, dir) = test_app();
        let cover = dir.path().join("c.png");
        image::RgbaImage::new(2, 2).save(&cover).unwrap();
        app.config.cover_dir = dir.path().to_string_lossy().to_string();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus_cover_field(&mut app);
        app.input_edit(KeyCode::Enter);

        let idx = app
            .ui
            .file_picker
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| e.name == "c.png")
            .unwrap();
        app.ui.file_picker.as_mut().unwrap().selected = idx;

        app.sync_picker_preview();
        assert!(app.picker_protocol.is_none(), "no decode without a request");
        assert!(app.picker_preview_path.is_none());

        app.input_cover_picker(KeyCode::Char(' '));
        app.sync_picker_preview();
        assert!(app.picker_protocol.is_some(), "decode happens on request");
        assert!(app.picker_preview_path.is_some());
    }

    // ── Key map, multi-line editing, validation, discard confirmation ──

    fn focus(app: &mut AppState, label: Message) {
        let i = app
            .ui
            .manual_form
            .as_ref()
            .unwrap()
            .field_index(label)
            .unwrap();
        let form = app.ui.manual_form.as_mut().unwrap();
        form.active = i;
        form.editing = false;
    }

    #[test]
    fn test_tab_moves_field_in_manual_form() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "X".into()));
        app.input_add(KeyCode::Tab);
        assert_eq!(
            app.ui.add_mode,
            AddMode::Manual,
            "Tab no longer toggles mode"
        );
        assert_eq!(app.ui.manual_form.as_ref().unwrap().active, 1);
    }

    #[test]
    fn test_esc_in_manual_add_returns_to_search() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "X".into()));
        app.input_add(KeyCode::Esc);
        assert_eq!(app.ui.add_mode, AddMode::Search);
        assert!(app.ui.manual_form.is_some(), "form kept on the add screen");
    }

    #[test]
    fn test_enter_on_description_inserts_newline() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        focus(&mut app, Message::FieldDescription);
        app.input_edit(KeyCode::Enter); // begin editing
        app.input_edit(KeyCode::Char('a'));
        app.input_edit(KeyCode::Enter); // newline
        app.input_edit(KeyCode::Char('b'));
        let form = app.ui.manual_form.as_ref().unwrap();
        assert!(form.text(Message::FieldDescription).ends_with("a\nb"));
        assert!(form.editing, "still editing the description");
        assert_eq!(app.ui.screen, ActiveScreen::EditItem, "not saved");
    }

    #[test]
    fn test_enter_on_single_line_stops_editing() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "X".into()));
        app.input_manual_form(KeyCode::Enter);
        assert!(app.ui.manual_form.as_ref().unwrap().editing);
        app.input_manual_form(KeyCode::Enter);
        assert!(!app.ui.manual_form.as_ref().unwrap().editing);
    }

    #[test]
    fn test_f2_submits_form() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "Новый".into()));
        app.input_manual_form(KeyCode::F(2));
        assert_eq!(app.ui.screen, ActiveScreen::Library);
    }

    #[test]
    fn test_shift_s_submits_form() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "Новый".into()));
        app.input_manual_form(KeyCode::Char('S'));
        assert_eq!(app.ui.screen, ActiveScreen::Library);
    }

    #[test]
    fn test_shift_s_types_uppercase_while_editing() {
        let (mut app, _dir) = test_app();
        app.ui.screen = ActiveScreen::AddItem;
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, String::new()));
        app.input_manual_form(KeyCode::Enter); // begin editing the title
        app.input_manual_form(KeyCode::Char('S'));
        assert_eq!(
            app.ui
                .manual_form
                .as_ref()
                .unwrap()
                .text(Message::FieldTitle),
            "S"
        );
        assert_eq!(app.ui.screen, ActiveScreen::AddItem, "not saved");
    }

    #[test]
    fn test_submit_error_marks_field_and_focuses_it() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        app.ui
            .manual_form
            .as_mut()
            .unwrap()
            .set_value(Message::FieldTitle, "  ");
        app.submit_manual_form();
        let form = app.ui.manual_form.as_ref().unwrap();
        let title = form.field_index(Message::FieldTitle).unwrap();
        assert_eq!(form.error_field, Some(title));
        assert_eq!(form.active, title);
    }

    #[test]
    fn test_invalid_number_marks_that_field() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "Фильм".into()));
        app.ui
            .manual_form
            .as_mut()
            .unwrap()
            .set_value(Message::FieldYear, "abc");
        app.submit_manual_form();
        let form = app.ui.manual_form.as_ref().unwrap();
        let year = form.field_index(Message::FieldYear).unwrap();
        assert_eq!(form.error_field, Some(year));
    }

    #[test]
    fn test_editing_clears_field_error() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "  ".into()));
        app.submit_manual_form();
        assert!(app.ui.manual_form.as_ref().unwrap().error_field.is_some());
        let form = app.ui.manual_form.as_mut().unwrap();
        form.editing = true;
        form.cursor = form.fields[form.active].value.len();
        form.insert_char('x');
        assert!(app.ui.manual_form.as_ref().unwrap().error_field.is_none());
    }

    #[test]
    fn test_dirty_cancel_asks_for_confirmation() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        {
            let form = app.ui.manual_form.as_mut().unwrap();
            let title = form.field_index(Message::FieldTitle).unwrap();
            form.active = title;
            form.begin_edit();
            form.insert_char('!');
        }
        app.input_edit(KeyCode::Esc); // stop editing the field
        app.input_edit(KeyCode::Esc); // ask to discard
        assert!(app.ui.manual_form.as_ref().unwrap().confirm_cancel);
        assert_eq!(app.ui.screen, ActiveScreen::EditItem);
        app.input_edit(KeyCode::Char('n'));
        assert!(!app.ui.manual_form.as_ref().unwrap().confirm_cancel);
        app.input_edit(KeyCode::Esc);
        app.input_edit(KeyCode::Char('y'));
        assert_eq!(app.ui.screen, ActiveScreen::Detail);
        assert!(app.ui.manual_form.is_none());
    }

    #[test]
    fn test_clean_cancel_closes_immediately() {
        let (mut app, _dir) = test_app();
        let id = seed_movie(&app);
        app.ui.detail_id = id;
        app.begin_edit_item();
        app.input_edit(KeyCode::Esc);
        assert_eq!(app.ui.screen, ActiveScreen::Detail);
        assert!(app.ui.manual_form.is_none());
    }

    #[test]
    fn test_clicking_footer_save_submits() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "Новый".into()));
        let save_idx = app.ui.manual_form.as_ref().unwrap().fields.len();
        app.input_form_mouse(Some(ClickTarget::FormField(save_idx)));
        assert_eq!(app.ui.screen, ActiveScreen::Library);
    }

    #[test]
    fn test_clicking_picker_cycles_value() {
        let (mut app, _dir) = test_app();
        app.ui.add_mode = AddMode::Manual;
        app.ui.manual_form = Some(ManualForm::new(ItemType::Movie, "X".into()));
        let edition = app
            .ui
            .manual_form
            .as_ref()
            .unwrap()
            .field_index(Message::FieldEdition)
            .unwrap();
        app.input_form_mouse(Some(ClickTarget::FormField(edition)));
        assert_eq!(app.ui.manual_form.as_ref().unwrap().active, edition);
        assert_eq!(
            app.ui
                .manual_form
                .as_ref()
                .unwrap()
                .picker_value(Message::FieldEdition),
            Some("Blu-ray")
        );
    }
}
