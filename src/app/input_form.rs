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
                    let form = self.ui.manual_form.as_mut().unwrap();
                    if form.fields[form.active].kind == FieldKind::Picker {
                        form.cycle_picker();
                    } else {
                        form.editing = true;
                        form.cursor = form.fields[form.active].value.len();
                    }
                }
            }
            _ => {}
        }
    }

    /// Validate and persist the manual form, or report the error in place.
    pub(super) fn submit_manual_form(&mut self) {
        let Some(form) = self.ui.manual_form.clone() else {
            return;
        };
        match manual::save_manual(&self.db, &self.rt, &form) {
            Ok(()) => {
                let title = form.text(Message::FieldTitle).to_string();
                self.notify(
                    i18n::fmt(self.config.language, Message::ToastAdded, &title),
                    NotificationLevel::Success,
                );
                self.ui.add_error = None;
                self.ui.add_mode = AddMode::Search;
                self.ui.manual_form = None;
                self.ui.screen = ActiveScreen::Library;
                self.needs_load = true;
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
