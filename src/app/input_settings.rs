use std::str::FromStr;

use crossterm::event::KeyCode;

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
        _ => 0,                    // about
    }
}

impl AppState {
    pub(super) fn input_settings_mouse(&mut self, target: Option<ClickTarget>) {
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

        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.ui.screen = ActiveScreen::Library,
            KeyCode::Left => {
                self.ui.settings_section = self.ui.settings_section.saturating_sub(1);
                self.ui.settings_cursor = 0;
            }
            KeyCode::Right => {
                self.ui.settings_section = (self.ui.settings_section + 1) % 4;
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
