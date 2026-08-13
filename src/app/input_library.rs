use std::str::FromStr;

use crossterm::event::KeyCode;

use crate::tui::state::{ActiveScreen, ClickTarget};
use crate::tui::theme::ThemeName;

use super::AppState;

impl AppState {
    pub(super) fn input_library_mouse(&mut self, target: Option<ClickTarget>) {
        if self.ui.search_active {
            return;
        }
        match target {
            Some(ClickTarget::Tab(tab)) => self.switch_tab(tab),
            Some(ClickTarget::ListItem(idx)) if idx < self.items.len() => {
                self.ui.selected = idx;
                // Open detail on click
                self.ui.detail_id = self.items[idx].id.clone();
                {
                    let id = self.ui.detail_id.clone();
                    self.load_detail_data(&id);
                }
                self.ui.detail_rating_input = false;
                self.ui.detail_rating_val.clear();
                self.ui.detail_delete_confirm = false;
                self.ui.screen = ActiveScreen::Detail;
            }
            _ => {}
        }
    }
    pub(super) fn input_library(&mut self, code: KeyCode) {
        if self.ui.search_active {
            match code {
                KeyCode::Esc => {
                    self.ui.search_active = false;
                    self.ui.search_query.clear();
                    self.needs_load = true;
                }
                KeyCode::Enter => {
                    self.ui.search_active = false;
                }
                KeyCode::Backspace => {
                    self.ui.search_query.pop();
                    self.needs_load = true;
                }
                KeyCode::Char(c) => {
                    self.ui.search_query.push(c);
                    self.needs_load = true;
                }
                _ => {}
            }
            return;
        }
        match code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Esc => self.running = false,
            KeyCode::Left => {
                let prev = if self.ui.active_tab == 0 {
                    3
                } else {
                    self.ui.active_tab - 1
                };
                self.switch_tab(prev);
            }
            KeyCode::Right => {
                let next = if self.ui.active_tab == 3 {
                    0
                } else {
                    self.ui.active_tab + 1
                };
                self.switch_tab(next);
            }
            KeyCode::Down => self.move_down(1),
            KeyCode::Up => self.move_up(1),
            KeyCode::Home => {
                self.ui.selected = 0;
                self.ui.scroll = 0;
            }
            KeyCode::End => {
                self.ui.selected = self.items.len().saturating_sub(1);
                self.ui.scroll = self.items.len();
            }
            KeyCode::PageDown => self.move_down(10),
            KeyCode::PageUp => self.move_up(10),
            KeyCode::Char('/') => self.ui.search_active = true,
            KeyCode::Char('h') | KeyCode::Char('?') => {
                self.ui.screen = ActiveScreen::Help;
            }
            KeyCode::Char('f') => self.cycle_filter(),
            KeyCode::Char('F') => {
                self.ui.status_filter = "all".into();
                self.needs_load = true;
            }
            KeyCode::Char('t') => {
                let next = ThemeName::from_str(&self.config.theme)
                    .unwrap_or(ThemeName::TokyoNight)
                    .next();
                self.config.theme = next.as_str().to_string();
                self.apply_setting_change();
            }
            KeyCode::Char('o') => {
                self.ui.settings_section = 0;
                self.ui.settings_cursor = 0;
                self.ui.settings_editing_key = false;
                self.ui.screen = ActiveScreen::Settings;
            }
            KeyCode::Char('a') => {
                self.ui.add_query.clear();
                self.ui.add_cursor = 0;
                self.ui.add_results.clear();
                self.ui.add_selected = 0;
                self.ui.add_scroll = 0;
                self.ui.add_searching = false;
                self.ui.add_searched = false;
                self.ui.screen = ActiveScreen::AddItem;
            }
            KeyCode::Char('d') => {
                if self.ui.selected < self.items.len() {
                    self.ui.detail_id = self.items[self.ui.selected].id.clone();
                    {
                        let id = self.ui.detail_id.clone();
                        self.load_detail_data(&id);
                    }
                    self.ui.detail_delete_confirm = true;
                    self.ui.screen = ActiveScreen::Detail;
                }
            }
            KeyCode::Enter if self.ui.selected < self.items.len() => {
                self.ui.detail_id = self.items[self.ui.selected].id.clone();
                {
                    let id = self.ui.detail_id.clone();
                    self.load_detail_data(&id);
                }
                self.ui.detail_rating_input = false;
                self.ui.detail_rating_val.clear();
                self.ui.detail_delete_confirm = false;
                self.ui.screen = ActiveScreen::Detail;
            }
            _ => {}
        }
    }
}
