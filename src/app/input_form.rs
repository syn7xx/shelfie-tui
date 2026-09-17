use crossterm::event::KeyCode;

use crate::i18n::{self, Message};
use crate::items::manual::{self, ManualError};
use crate::tui::state::{
    ActiveScreen, AddMode, ClickTarget, FieldKind, ManualForm, NotificationLevel,
};

use super::AppState;

impl AppState {
    /// Handle mouse clicks on the manual-entry form.
    pub fn input_form_mouse(&mut self, target: Option<ClickTarget>) {
        let Some(ClickTarget::FormField(idx)) = target else {
            return;
        };
        let save_idx = self.ui.manual_form.as_ref().map(|f| f.fields.len());
        let confirm = self
            .ui
            .manual_form
            .as_ref()
            .map(|f| f.confirm_cancel)
            .unwrap_or(false);
        if Some(idx) == save_idx {
            if !confirm {
                self.submit_manual_form();
            }
            return;
        }
        if let Some(form) = self.ui.manual_form.as_mut() {
            form.confirm_cancel = false;
        }
        self.ui.focus_form_field(idx);
        let is_picker = self
            .ui
            .manual_form
            .as_ref()
            .and_then(|f| f.fields.get(idx))
            .map(|f| f.kind == FieldKind::Picker)
            .unwrap_or(false);
        if is_picker {
            if let Some(form) = self.ui.manual_form.as_mut() {
                form.cycle_picker();
            }
        }
    }

    /// Handle keyboard input while the manual-entry (offline) form is shown.
    pub fn input_manual_form(&mut self, code: KeyCode) {
        if self
            .ui
            .manual_form
            .as_ref()
            .map(|f| f.confirm_cancel)
            .unwrap_or(false)
        {
            self.input_discard_confirm(code);
            return;
        }

        let editing = self
            .ui
            .manual_form
            .as_ref()
            .map(|f| f.editing)
            .unwrap_or(false);
        if editing {
            self.input_form_edit(code);
            return;
        }

        match code {
            KeyCode::Tab | KeyCode::Down => self.form_move(true),
            KeyCode::BackTab | KeyCode::Up => self.form_move(false),
            KeyCode::Enter => self.activate_form_field(),
            // F2, or Shift+S (also Cyrillic-layout Shift+S -> 'Ы') saves the form.
            KeyCode::F(2) | KeyCode::Char('S') | KeyCode::Char('Ы') => self.submit_manual_form(),
            KeyCode::Left => self.form_cycle_picker(false),
            KeyCode::Right => self.form_cycle_picker(true),
            KeyCode::Esc => self.form_escape(),
            _ => {}
        }
    }

    /// Route keys while a text field is being edited.
    fn input_form_edit(&mut self, code: KeyCode) {
        let multiline = self
            .ui
            .manual_form
            .as_ref()
            .map(|f| f.active_multiline())
            .unwrap_or(false);
        let Some(form) = self.ui.manual_form.as_mut() else {
            return;
        };
        match code {
            KeyCode::Esc => form.stop_edit(),
            KeyCode::Enter => {
                if multiline {
                    form.insert_newline();
                } else {
                    form.stop_edit();
                }
            }
            KeyCode::Backspace => form.backspace(),
            KeyCode::Delete => form.delete_next(),
            KeyCode::Left => form.cursor_left(),
            KeyCode::Right => form.cursor_right(),
            KeyCode::Home => form.cursor_home(),
            KeyCode::End => form.cursor_end(),
            KeyCode::Up => {
                if multiline {
                    form.cursor_up();
                } else {
                    form.stop_edit();
                    form.move_up();
                }
            }
            KeyCode::Down => {
                if multiline {
                    form.cursor_down();
                } else {
                    form.stop_edit();
                    form.move_down();
                }
            }
            KeyCode::Tab => {
                form.stop_edit();
                form.move_down();
            }
            KeyCode::BackTab => {
                form.stop_edit();
                form.move_up();
            }
            KeyCode::Char(c) => form.insert_char(c),
            _ => {}
        }
    }

    /// Handle the y/n prompt shown when discarding unsaved changes.
    fn input_discard_confirm(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('н') | KeyCode::Char('Н') => {
                self.cancel_edit()
            }
            KeyCode::Esc
            | KeyCode::Char('n')
            | KeyCode::Char('N')
            | KeyCode::Char('т')
            | KeyCode::Char('Т') => {
                if let Some(form) = self.ui.manual_form.as_mut() {
                    form.confirm_cancel = false;
                }
            }
            _ => {}
        }
    }

    fn form_move(&mut self, down: bool) {
        if let Some(form) = self.ui.manual_form.as_mut() {
            if down {
                form.move_down();
            } else {
                form.move_up();
            }
        }
    }

    fn form_cycle_picker(&mut self, forward: bool) {
        if let Some(form) = self.ui.manual_form.as_mut() {
            let is_picker = form
                .fields
                .get(form.active)
                .map(|f| f.kind == FieldKind::Picker)
                .unwrap_or(false);
            if is_picker {
                if forward {
                    form.cycle_picker();
                } else {
                    form.cycle_picker_back();
                }
            }
        }
    }

    /// Activate the active field: edit text, cycle a picker, browse a cover,
    /// or submit when the save row is active.
    fn activate_form_field(&mut self) {
        let kind = self
            .ui
            .manual_form
            .as_ref()
            .and_then(|f| f.fields.get(f.active).map(|field| field.kind));
        match kind {
            Some(FieldKind::Picker) => self.form_cycle_picker(true),
            Some(FieldKind::CoverPath) => self.open_cover_picker(),
            Some(FieldKind::Text | FieldKind::Number | FieldKind::Description) => {
                if let Some(form) = self.ui.manual_form.as_mut() {
                    form.begin_edit();
                }
            }
            None => self.submit_manual_form(),
        }
    }

    /// Progressive Esc: on the edit screen ask before discarding changes; on the
    /// add screen return to provider search, keeping the typed values.
    fn form_escape(&mut self) {
        if self.ui.screen != ActiveScreen::EditItem {
            self.ui.add_mode = AddMode::Search;
            return;
        }
        let dirty = self
            .ui
            .manual_form
            .as_ref()
            .map(|f| f.dirty)
            .unwrap_or(false);
        if dirty {
            if let Some(form) = self.ui.manual_form.as_mut() {
                form.confirm_cancel = true;
            }
        } else {
            self.cancel_edit();
        }
    }

    /// Handle keyboard input on the dedicated edit screen.
    pub fn input_edit(&mut self, code: KeyCode) {
        self.input_manual_form(code);
    }

    /// Leave the edit screen without saving anything.
    pub fn cancel_edit(&mut self) {
        self.ui.manual_form = None;
        self.ui.add_error = None;
        self.ui.screen = ActiveScreen::Detail;
    }

    /// Open the edit form for the record shown on the detail screen.
    pub fn begin_edit_item(&mut self) {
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

    /// Which form field, if any, caused a validation error.
    fn error_field_index(form: &ManualForm, error: &ManualError) -> Option<usize> {
        match error {
            ManualError::EmptyTitle => form.field_index(Message::FieldTitle),
            ManualError::InvalidNumber { label } => form.field_index(*label),
            ManualError::CoverRead(_) | ManualError::CoverImage(_) => {
                form.field_index(Message::FieldCoverPath)
            }
            _ => None,
        }
    }

    /// Validate and persist the manual form, or report the error in place.
    /// Creating and editing share this path; the form context picks the target.
    pub fn submit_manual_form(&mut self) {
        let Some(form) = self.ui.manual_form.clone() else {
            return;
        };
        if form.confirm_cancel {
            return;
        }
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
                if let Some(form) = self.ui.manual_form.as_mut() {
                    form.clear_error();
                    form.confirm_cancel = false;
                }
            }
            Err(e) => {
                let msg = e.message(self.config.language);
                let field = Self::error_field_index(&form, &e);
                self.notify(msg.clone(), NotificationLevel::Warning);
                self.ui.add_error = Some(msg);
                if let Some(form) = self.ui.manual_form.as_mut() {
                    form.confirm_cancel = false;
                    match field {
                        Some(i) => {
                            form.set_error_field(i);
                            form.active = i;
                            form.editing = false;
                            form.scroll_row = 0;
                            form.scroll_col = 0;
                        }
                        None => form.clear_error(),
                    }
                }
            }
        }
    }
}
