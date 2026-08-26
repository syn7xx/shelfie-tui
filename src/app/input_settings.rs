use std::str::FromStr;

use crossterm::event::KeyCode;

use crate::backup::{self, ImportMode};
use crate::i18n::{self, Message};
use crate::provider::ProviderName;
use crate::tui::state::{ActiveScreen, ClickTarget, ITEM_TYPES, NotificationLevel};
use crate::tui::theme::ThemeName;

use super::AppState;

/// Number of editable options per settings section.
fn options_count(section: usize) -> usize {
    match section {
        0 => 2,                    // theme, language
        1 => ITEM_TYPES.len(),     // one toggle per entity
        2 => ITEM_TYPES.len() + 1, // one provider per entity + TMDB api key
        3 => 3,                    // data: path, export, import
        _ => 0,                    // about
    }
}

impl AppState {
    pub(super) fn input_settings_mouse(&mut self, target: Option<ClickTarget>) {
        if self.ui.backup_dialog_open {
            if let Some(ClickTarget::ImportDialogOption(i)) = target {
                self.ui.backup_dialog_open = false;
                self.run_import(i);
            }
            return;
        }
        match target {
            Some(ClickTarget::SettingsSection(i)) => {
                self.ui.settings_section = i;
                self.ui.settings_cursor = 0;
                self.ui.settings_editing_key = false;
            }
            Some(ClickTarget::SettingsOption(i)) => {
                self.ui.settings_cursor = i;
            }
            Some(ClickTarget::Close) => self.ui.screen = ActiveScreen::Library,
            _ => {}
        }
    }

    pub(super) fn input_settings(&mut self, code: KeyCode) {
        if self.ui.backup_dialog_open {
            match code {
                KeyCode::Esc => self.ui.backup_dialog_open = false,
                KeyCode::Up => {
                    self.ui.backup_dialog_selected =
                        self.ui.backup_dialog_selected.saturating_sub(1);
                }
                KeyCode::Down => {
                    if self.ui.backup_dialog_selected + 1 < 3 {
                        self.ui.backup_dialog_selected += 1;
                    }
                }
                KeyCode::Enter => {
                    let selected = self.ui.backup_dialog_selected;
                    self.ui.backup_dialog_open = false;
                    self.run_import(selected);
                }
                _ => {}
            }
            return;
        }

        if self.ui.settings_editing_key {
            match code {
                KeyCode::Esc => self.ui.settings_editing_key = false,
                KeyCode::Enter => {
                    self.config.tmdb.api_key = self.ui.settings_key_val.clone();
                    self.ui.settings_editing_key = false;
                    self.apply_setting_change();
                }
                KeyCode::Backspace => {
                    self.ui.settings_key_val.pop();
                }
                KeyCode::Char(c) => {
                    self.ui.settings_key_val.push(c);
                }
                _ => {}
            }
            return;
        }

        if self.ui.backup_editing {
            match code {
                KeyCode::Esc => {
                    self.ui.backup_editing = false;
                    self.ui.backup_edit_val.clear();
                }
                KeyCode::Enter => {
                    if self.ui.backup_edit_val.trim().is_empty() {
                        self.notify(
                            i18n::t(self.config.language, Message::ToastPathEmpty),
                            NotificationLevel::Warning,
                        );
                    } else {
                        self.ui.backup_path = self.ui.backup_edit_val.clone();
                        self.ui.backup_editing = false;
                        self.ui.backup_edit_val.clear();
                    }
                }
                KeyCode::Backspace => {
                    self.ui.backup_edit_val.pop();
                }
                KeyCode::Char(c) => {
                    self.ui.backup_edit_val.push(c);
                }
                _ => {}
            }
            return;
        }

        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.ui.screen = ActiveScreen::Library,
            KeyCode::Left => {
                self.ui.settings_section = self.ui.settings_section.saturating_sub(1);
                self.ui.settings_cursor = 0;
            }
            KeyCode::Right => {
                self.ui.settings_section = (self.ui.settings_section + 1) % 5;
                self.ui.settings_cursor = 0;
            }
            KeyCode::Up => {
                self.ui.settings_cursor = self.ui.settings_cursor.saturating_sub(1);
            }
            KeyCode::Down => {
                let max = options_count(self.ui.settings_section);
                if self.ui.settings_cursor + 1 < max {
                    self.ui.settings_cursor += 1;
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.cycle_setting(),
            _ => {}
        }
    }

    fn cycle_setting(&mut self) {
        match self.ui.settings_section {
            0 => self.cycle_general(),
            1 => self.cycle_tabs(),
            2 => self.cycle_providers(),
            3 => self.cycle_data(),
            _ => {}
        }
    }

    fn cycle_general(&mut self) {
        match self.ui.settings_cursor {
            0 => {
                let next = ThemeName::from_str(&self.config.theme)
                    .unwrap_or(ThemeName::TokyoNight)
                    .next();
                self.config.theme = next.as_str().to_string();
            }
            1 => {
                self.config.language = self.config.language.next();
            }
            _ => {}
        }
        self.apply_setting_change();
    }

    fn cycle_tabs(&mut self) {
        if self.ui.settings_cursor >= ITEM_TYPES.len() {
            return;
        }
        let item_type = ITEM_TYPES[self.ui.settings_cursor];
        let current = self.config.tabs.get(item_type);
        if current && self.config.tabs.visible_count() == 1 {
            self.notify(
                i18n::t(self.config.language, Message::ToastMinOneTab),
                NotificationLevel::Warning,
            );
            return;
        }
        self.config.tabs.set(item_type, !current);
        self.apply_setting_change();
    }

    fn cycle_providers(&mut self) {
        if self.ui.settings_cursor < ITEM_TYPES.len() {
            let item_type = ITEM_TYPES[self.ui.settings_cursor];
            let current = self.config.providers.get(item_type);
            let available = ProviderName::available_for(item_type);
            let pos = available.iter().position(|p| *p == current).unwrap_or(0);
            let next = available[(pos + 1) % available.len()];
            self.config.providers.set(item_type, next);
            self.apply_setting_change();
        } else if self.ui.settings_cursor == ITEM_TYPES.len() {
            self.ui.settings_editing_key = true;
            self.ui.settings_key_val = self.config.tmdb.api_key.clone();
        }
    }

    fn cycle_data(&mut self) {
        match self.ui.settings_cursor {
            0 => {
                self.ui.backup_editing = true;
                self.ui.backup_edit_val = self.ui.backup_path.clone();
            }
            1 => self.run_export(),
            2 => {
                self.ui.backup_dialog_open = true;
                self.ui.backup_dialog_selected = 1;
            }
            _ => {}
        }
    }

    fn run_export(&mut self) {
        let path = backup::resolve_path(&self.ui.backup_path);
        let db = self.db.clone();
        let result = self
            .rt
            .block_on(async move { backup::export_json(&db, &path).await });
        match result {
            Ok(n) => self.notify(
                i18n::fmt(self.config.language, Message::ToastExported, &n.to_string()),
                NotificationLevel::Success,
            ),
            Err(e) => self.notify(
                i18n::fmt(
                    self.config.language,
                    Message::ToastExportFailed,
                    &e.to_string(),
                ),
                NotificationLevel::Error,
            ),
        }
    }

    /// `selected`: 0 = Replace, 1 = Merge, 2 = Cancel.
    fn run_import(&mut self, selected: usize) {
        let mode = match selected {
            0 => ImportMode::Replace,
            1 => ImportMode::Merge,
            _ => return,
        };
        let path = backup::resolve_path(&self.ui.backup_path);
        let db = self.db.clone();
        let result = self
            .rt
            .block_on(async move { backup::import_json(&db, &path, mode).await });
        match result {
            Ok(s) => {
                self.notify(
                    i18n::fmt2(
                        self.config.language,
                        Message::ToastImported,
                        &s.imported.to_string(),
                        &s.skipped.to_string(),
                    ),
                    NotificationLevel::Success,
                );
                self.needs_load = true;
            }
            Err(e) => self.notify(
                i18n::fmt(
                    self.config.language,
                    Message::ToastImportFailed,
                    &e.to_string(),
                ),
                NotificationLevel::Error,
            ),
        }
    }

    pub(super) fn apply_setting_change(&mut self) {
        let data_dir = self.data_dir.clone();
        if let Err(e) = self.config.save(&data_dir) {
            self.notify(
                i18n::fmt(self.config.language, Message::ToastSaveFailed, &e),
                NotificationLevel::Error,
            );
        }
        self.theme_name = ThemeName::from_str(&self.config.theme).unwrap_or(ThemeName::TokyoNight);
        self.theme = crate::tui::theme::Theme::from_name(self.theme_name);
        self.ui.locale = self.config.language;
        self.ensure_active_tab_visible();
    }
}
