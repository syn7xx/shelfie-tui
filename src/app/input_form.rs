use crossterm::event::KeyCode;

use crate::i18n::{self, Message};
use crate::items::manual::{self, ManualError};
use crate::tui::state::{ActiveScreen, AddMode, ClickTarget, FieldKind, NotificationLevel};

use super::AppState;

impl AppState {
    /// Handle mouse clicks on the manual-entry form.
    pub(super) fn input_form_mouse(&mut self, target: Option<ClickTarget>) {
        let Some(ClickTarget::FormField(idx)) = target else {
            return;
        };
        let save_idx = self.ui.manual_form.as_ref().map(|f| f.fields.len());
        if Some(idx) == save_idx {
            self.submit_manual_form();
        } else {
            self.ui.focus_form_field(idx);
        }
    }

    /// Handle keyboard input while the manual-entry (offline) form is shown.
    pub(super) fn input_manual_form(&mut self, code: KeyCode) {
        let Some(editing) = self.ui.manual_form.as_ref().map(|f| f.editing) else {
            return;
        };

        if editing {
            let form = self.ui.manual_form.as_mut().unwrap();
            let idx = form.active;
            match code {
                KeyCode::Enter | KeyCode::Esc => form.editing = false,
                KeyCode::Backspace => {
                    let prev = Self::prev_char_boundary(&form.fields[idx].value, form.cursor);
                    if prev < form.cursor {
                        form.fields[idx].value.remove(prev);
                        form.cursor = prev;
                    }
                }
                KeyCode::Left => {
                    form.cursor = Self::prev_char_boundary(&form.fields[idx].value, form.cursor);
                }
                KeyCode::Right => {
                    form.cursor = Self::next_char_boundary(&form.fields[idx].value, form.cursor);
                }
                KeyCode::Char(c) => {
                    let cursor = form.cursor;
                    form.fields[idx].value.insert(cursor, c);
                    form.cursor += c.len_utf8();
                }
                _ => {}
            }
            return;
        }

        match code {
            KeyCode::Tab => self.ui.toggle_add_mode(),
            KeyCode::Esc => self.ui.add_mode = AddMode::Search,
            KeyCode::Up => {
                if let Some(form) = self.ui.manual_form.as_mut() {
                    form.move_up();
                }
            }
            KeyCode::Down => {
                if let Some(form) = self.ui.manual_form.as_mut() {
                    form.move_down();
                }
            }
            KeyCode::Enter => {
                let is_save = self
                    .ui
                    .manual_form
                    .as_ref()
                    .map(|f| f.is_save_row())
                    .unwrap_or(false);
                if is_save {
                    self.submit_manual_form();
                } else {
                    let kind = {
                        let form = self.ui.manual_form.as_ref().unwrap();
                        form.fields[form.active].kind
                    };
                    match kind {
                        FieldKind::Picker => {
                            self.ui.manual_form.as_mut().unwrap().cycle_picker();
                        }
                        FieldKind::CoverPath => self.open_cover_picker(),
                        FieldKind::Text | FieldKind::Number => {
                            let form = self.ui.manual_form.as_mut().unwrap();
                            form.editing = true;
                            form.cursor = form.fields[form.active].value.len();
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Handle keyboard input on the dedicated edit screen.
    pub(super) fn input_edit(&mut self, code: KeyCode) {
        let editing = self
            .ui
            .manual_form
            .as_ref()
            .map(|f| f.editing)
            .unwrap_or(false);
        if !editing {
            // Esc leaves the form only when no field is being edited; there is
            // no search/offline mode to toggle on this screen.
            if code == KeyCode::Esc {
                self.cancel_edit();
                return;
            }
            if code == KeyCode::Tab {
                return;
            }
        }
        self.input_manual_form(code);
    }

    /// Leave the edit screen without saving anything.
    pub(super) fn cancel_edit(&mut self) {
        self.ui.manual_form = None;
        self.ui.add_error = None;
        self.ui.screen = ActiveScreen::Detail;
    }

    /// Open the edit form for the record shown on the detail screen.
    pub(super) fn begin_edit_item(&mut self) {
        let id = self.ui.detail_id.clone();
        if id.is_empty() {
            return;
        }
        match manual::load_form(&self.db, &self.rt, &id) {
            Ok(form) => {
                self.ui.add_error = None;
                self.ui.manual_form = Some(form);
                self.ui.screen = ActiveScreen::EditItem;
            }
            Err(e) => {
                let msg = e.message(self.config.language);
                self.notify(msg, NotificationLevel::Warning);
            }
        }
    }

    /// Validate and persist the manual form, or report the error in place.
    /// Creating and editing share this path; the form context picks the target.
    pub(super) fn submit_manual_form(&mut self) {
        let Some(form) = self.ui.manual_form.clone() else {
            return;
        };
        let edit_id = form.context.item_id().map(str::to_string);
        let result = match &edit_id {
            Some(id) => manual::update_manual(&self.db, &self.rt, id, &form),
            None => manual::save_manual(&self.db, &self.rt, &form),
        };

        match result {
            Ok(()) => {
                let title = form.text(Message::FieldTitle).to_string();
                self.ui.add_error = None;
                self.ui.manual_form = None;
                self.ui.add_mode = AddMode::Search;
                self.needs_load = true;
                match edit_id {
                    Some(id) => {
                        self.notify(
                            i18n::fmt(self.config.language, Message::ToastUpdated, &title),
                            NotificationLevel::Success,
                        );
                        self.ui.detail_id = id.clone();
                        self.load_detail_data(&id);
                        self.ui.screen = ActiveScreen::Detail;
                    }
                    None => {
                        self.notify(
                            i18n::fmt(self.config.language, Message::ToastAdded, &title),
                            NotificationLevel::Success,
                        );
                        self.ui.screen = ActiveScreen::Library;
                    }
                }
            }
            Err(ManualError::Duplicate { title, platform }) => {
                self.notify_duplicate(title, platform);
            }
            Err(e) => {
                let msg = e.message(self.config.language);
                self.notify(msg.clone(), NotificationLevel::Warning);
                self.ui.add_error = Some(msg);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::db::models::MovieDetails;
    use crate::i18n::Message;
    use crate::tui::state::{ItemType, ManualForm};

    fn test_app() -> (AppState, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let path = dir.path().join("test.db");
        let path = path.to_str().unwrap().to_string();
        let pool = rt.block_on(crate::db::init(&path)).unwrap();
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
            crate::db::queries::create_movie(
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
            .block_on(crate::db::queries::get_item(&pool, &id))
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
            .block_on(crate::db::queries::get_item(&pool, &id))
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
        assert!(chosen.ends_with("sub/cover.png"), "field filled: {chosen}");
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
}
