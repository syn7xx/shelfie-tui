use std::path::PathBuf;

use crossterm::event::KeyCode;

use crate::i18n::Message;
use crate::tui::file_picker;
use crate::tui::state::{ClickTarget, FilePicker};

use super::AppState;

/// Outcome of a key press while the cover browser is open, resolved before
/// touching `self` again to avoid overlapping mutable borrows.
enum PickerAction {
    None,
    Close,
    Choose(PathBuf),
}

impl AppState {
    /// Open the cover browser in the configured (or home) directory.
    pub(super) fn open_cover_picker(&mut self) {
        let start = file_picker::resolve_start_dir(&self.config.cover_dir, file_picker::home_dir());
        self.ui.file_picker = Some(FilePicker::open(start));
    }

    /// Close the browser and drop its preview.
    pub(super) fn close_cover_picker(&mut self) {
        self.ui.file_picker = None;
        self.picker_protocol = None;
        self.picker_preview_path = None;
    }

    /// Handle a key while the cover browser is open.
    pub(super) fn input_cover_picker(&mut self, code: KeyCode) {
        let rows = self.visible_rows.max(1);
        let action = {
            let Some(picker) = self.ui.file_picker.as_mut() else {
                return;
            };
            match code {
                KeyCode::Esc => PickerAction::Close,
                KeyCode::Up => {
                    picker.move_by(-1, rows);
                    PickerAction::None
                }
                KeyCode::Down => {
                    picker.move_by(1, rows);
                    PickerAction::None
                }
                KeyCode::Char('.') => {
                    picker.toggle_hidden();
                    PickerAction::None
                }
                KeyCode::Char(' ') => {
                    picker.toggle_preview();
                    PickerAction::None
                }
                KeyCode::Backspace | KeyCode::Left => {
                    picker.go_up();
                    PickerAction::None
                }
                KeyCode::Enter => {
                    if picker.enter_selected_dir() {
                        PickerAction::None
                    } else if let Some(path) = picker.selected_file() {
                        PickerAction::Choose(path)
                    } else {
                        PickerAction::None
                    }
                }
                _ => PickerAction::None,
            }
        };

        match action {
            PickerAction::Close => self.close_cover_picker(),
            PickerAction::Choose(path) => self.apply_cover_choice(path),
            PickerAction::None => {}
        }
    }

    /// Handle a click while the cover browser is open.
    pub(super) fn input_cover_picker_mouse(&mut self, target: Option<ClickTarget>) {
        let Some(ClickTarget::FilePickerRow(idx)) = target else {
            return;
        };
        let action = {
            let Some(picker) = self.ui.file_picker.as_mut() else {
                return;
            };
            if idx >= picker.entries.len() {
                return;
            }
            picker.selected = idx;
            if picker.enter_selected_dir() {
                PickerAction::None
            } else if let Some(path) = picker.selected_file() {
                PickerAction::Choose(path)
            } else {
                PickerAction::None
            }
        };

        match action {
            PickerAction::Choose(path) => self.apply_cover_choice(path),
            PickerAction::Close | PickerAction::None => {}
        }
    }

    /// Fill the cover field with the chosen file and remember its directory.
    fn apply_cover_choice(&mut self, path: PathBuf) {
        if let Some(form) = self.ui.manual_form.as_mut() {
            form.set_value(Message::FieldCoverPath, &path.to_string_lossy());
        }
        if let Some(dir) = path.parent() {
            let dir = dir.to_string_lossy().to_string();
            if self.config.cover_dir != dir {
                self.config.cover_dir = dir;
                self.persist_config();
            }
        }
        self.close_cover_picker();
    }

    fn persist_config(&mut self) {
        if let Err(e) = self.config.save(&self.data_dir) {
            log::warn!("failed to persist config: {e}");
        }
    }

    /// Decode the preview only when the user explicitly requested it for the
    /// highlighted file; otherwise drop any existing preview.
    pub(super) fn sync_picker_preview(&mut self) {
        let target = self.ui.file_picker.as_ref().and_then(|p| {
            if p.show_preview {
                p.preview_target()
            } else {
                None
            }
        });
        if target == self.picker_preview_path {
            return;
        }
        self.picker_protocol = None;
        self.picker_preview_path = target.clone();
        let Some(path) = target else {
            return;
        };
        let Ok(bytes) = std::fs::read(&path) else {
            return;
        };
        let Ok(img) = image::load_from_memory(&bytes) else {
            return;
        };
        let picker = self.cover_picker.get_or_insert_with(|| {
            ratatui_image::picker::Picker::from_query_stdio()
                .unwrap_or_else(|_| ratatui_image::picker::Picker::from_fontsize((7, 14)))
        });
        self.picker_protocol = Some(picker.new_resize_protocol(img));
    }
}
