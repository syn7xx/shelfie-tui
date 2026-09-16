use crossterm::event::KeyCode;

use crate::i18n::{self, Message};
use crate::items::{self, SaveError};
use crate::tui::state::{
    ActiveScreen, AddMode, ClickTarget, EDITIONS, ITEM_TYPES, ItemType, NotificationLevel,
    PLATFORMS,
};

use super::AppState;

impl AppState {
    pub(super) fn input_add_mouse(&mut self, target: Option<ClickTarget>) {
        // Manual / offline mode
        if self.ui.add_mode == AddMode::Manual {
            self.input_form_mouse(target);
            return;
        }

        // Edition / platform picker mode
        if self.ui.add_pending.is_some() {
            let max = match ITEM_TYPES[self.ui.active_tab] {
                ItemType::Movie => EDITIONS.len(),
                ItemType::Game => PLATFORMS.len(),
                _ => 1,
            };
            match target {
                Some(ClickTarget::PickerOption(idx)) if idx < max => {
                    self.ui.add_selected = idx;
                }
                Some(ClickTarget::Close) => {
                    self.ui.add_pending = None;
                }
                _ => {}
            }
            return;
        }

        match target {
            Some(ClickTarget::AddResult(idx)) if idx < self.ui.add_results.len() => {
                if self.ui.add_searching {
                    return;
                }
                self.ui.add_selected = idx;
            }
            Some(ClickTarget::Close) => {
                self.ui.add_error = None;
                self.ui.screen = ActiveScreen::Library;
            }
            _ => {}
        }
    }
    pub(super) fn input_add(&mut self, code: KeyCode) {
        // Manual / offline mode
        if self.ui.add_mode == AddMode::Manual {
            self.input_manual_form(code);
            return;
        }

        // Edition / platform picker mode
        if self.ui.add_pending.is_some() {
            let max = match ITEM_TYPES[self.ui.active_tab] {
                ItemType::Movie => EDITIONS.len(),
                ItemType::Game => PLATFORMS.len(),
                _ => 1,
            };
            match code {
                KeyCode::Esc => {
                    self.ui.add_pending = None;
                }
                KeyCode::Enter => {
                    let r = self.ui.add_pending.take().unwrap();
                    let title = r.title.clone();
                    let item_type = ITEM_TYPES[self.ui.active_tab];
                    match items::save_from_provider(
                        &self.db,
                        &self.rt,
                        item_type,
                        &r,
                        self.ui.add_selected,
                    ) {
                        Ok(()) => {
                            self.notify(
                                i18n::fmt(self.config.language, Message::ToastAdded, &title),
                                NotificationLevel::Success,
                            );
                            self.ui.screen = ActiveScreen::Library;
                            self.needs_load = true;
                        }
                        Err(SaveError::Duplicate { title, platform }) => {
                            self.notify_duplicate(title, platform);
                        }
                    }
                }
                KeyCode::Up => {
                    if self.ui.add_selected > 0 {
                        self.ui.add_selected -= 1;
                    } else {
                        self.ui.add_selected = max.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if self.ui.add_selected + 1 < max {
                        self.ui.add_selected += 1;
                    } else {
                        self.ui.add_selected = 0;
                    }
                }
                _ => {}
            }
            return;
        }

        match code {
            KeyCode::Tab => self.ui.enter_add_manual(),
            KeyCode::Esc => {
                self.ui.add_error = None;
                self.ui.screen = ActiveScreen::Library;
            }
            KeyCode::Enter => {
                if self.ui.add_searching {
                    return;
                }
                if !self.ui.add_results.is_empty() {
                    let idx = self.ui.add_selected;
                    if idx < self.ui.add_results.len() {
                        let r = self.ui.add_results[idx].clone();
                        if ITEM_TYPES[self.ui.active_tab] == ItemType::Movie
                            || ITEM_TYPES[self.ui.active_tab] == ItemType::Game
                        {
                            self.ui.add_pending = Some(r);
                            self.ui.add_selected = 0;
                        } else {
                            let title = r.title.clone();
                            let item_type = ITEM_TYPES[self.ui.active_tab];
                            match items::save_from_provider(&self.db, &self.rt, item_type, &r, 0) {
                                Ok(()) => {
                                    self.notify(
                                        i18n::fmt(
                                            self.config.language,
                                            Message::ToastAdded,
                                            &title,
                                        ),
                                        NotificationLevel::Success,
                                    );
                                    self.ui.screen = ActiveScreen::Library;
                                    self.needs_load = true;
                                }
                                Err(SaveError::Duplicate { title, platform }) => {
                                    self.notify_duplicate(title, platform);
                                }
                            }
                        }
                    }
                } else if !self.ui.add_query.is_empty() {
                    self.do_provider_search();
                }
            }
            KeyCode::Up => {
                if self.ui.add_selected > 0 {
                    self.ui.add_selected -= 1;
                    if self.ui.add_selected < self.ui.add_scroll {
                        self.ui.add_scroll = self.ui.add_selected;
                    }
                } else if !self.ui.add_results.is_empty() {
                    let last = self.ui.add_results.len() - 1;
                    self.ui.add_selected = last;
                    self.ui.add_scroll = last.saturating_sub(self.visible_rows.saturating_sub(1));
                }
            }
            KeyCode::Down => {
                if self.ui.add_selected + 1 < self.ui.add_results.len() {
                    self.ui.add_selected += 1;
                    if self.ui.add_selected >= self.ui.add_scroll + self.visible_rows {
                        self.ui.add_scroll = self
                            .ui
                            .add_selected
                            .saturating_sub(self.visible_rows.saturating_sub(1));
                    }
                } else if !self.ui.add_results.is_empty() {
                    self.ui.add_selected = 0;
                    self.ui.add_scroll = 0;
                }
            }
            KeyCode::Backspace => {
                let prev = Self::prev_char_boundary(&self.ui.add_query, self.ui.add_cursor);
                if prev < self.ui.add_cursor {
                    self.ui.add_query.remove(prev);
                    self.ui.add_cursor = prev;
                }
                self.ui.add_searched = false;
                self.ui.add_results.clear();
                self.ui.add_scroll = 0;
            }
            KeyCode::Left => {
                self.ui.add_cursor =
                    Self::prev_char_boundary(&self.ui.add_query, self.ui.add_cursor);
            }
            KeyCode::Right => {
                self.ui.add_cursor =
                    Self::next_char_boundary(&self.ui.add_query, self.ui.add_cursor);
            }
            KeyCode::Char(c) => {
                self.ui.add_error = None;
                self.ui.add_query.insert(self.ui.add_cursor, c);
                self.ui.add_cursor += c.len_utf8();
                self.ui.add_searched = false;
                self.ui.add_results.clear();
                self.ui.add_scroll = 0;
            }
            _ => {}
        }
    }

    fn do_provider_search(&mut self) {
        let item_type = ITEM_TYPES[self.ui.active_tab];
        let query = self.ui.add_query.clone();
        self.ui.add_searching = true;

        let results = items::do_provider_search(&self.rt, item_type, &query);

        self.ui.add_searching = false;
        self.ui.add_searched = true;
        self.ui.add_selected = 0;
        self.ui.add_scroll = 0;

        self.ui.add_results = match results {
            Ok(items) => items,
            Err(e) => {
                self.notify(
                    i18n::fmt(
                        self.config.language,
                        Message::ToastSearchError,
                        &e.to_string(),
                    ),
                    NotificationLevel::Error,
                );
                Vec::new()
            }
        };
    }

    /// Build and show the localized duplicate-item warning.
    pub(super) fn notify_duplicate(&mut self, title: String, platform: Option<String>) {
        let msg = match platform {
            Some(p) => i18n::fmt2(self.config.language, Message::DupWithPlatform, &title, &p),
            None => i18n::fmt(self.config.language, Message::DupItem, &title),
        };
        self.notify(msg.clone(), NotificationLevel::Warning);
        self.ui.add_error = Some(msg);
    }
}
