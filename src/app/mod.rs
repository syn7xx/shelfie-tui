mod input_add;
mod input_detail;
mod input_library;

use crossterm::event::{self, Event, KeyCode};
use ratatui::{Frame, Terminal};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::io;
use std::str::FromStr;

use crate::db;
use crate::tui::screens::{add_item, detail, help, library};
use crate::tui::state::{
    ActiveScreen, DetailData, ITEM_TYPES, ListItem, STATUS_FILTERS, TAB_CD, UiState, latin_key,
};
use crate::tui::theme::{Theme, ThemeName};

pub struct AppState {
    pub running: bool,
    pub db: sqlx::SqlitePool,
    pub rt: tokio::runtime::Runtime,
    pub data_dir: String,
    pub ui: UiState,
    pub items: Vec<ListItem>,
    pub needs_load: bool,
    pub theme: Theme,
    pub theme_name: ThemeName,
    pub detail_data: Option<DetailData>,
    pub cover_picker: Option<Picker>,
    pub cover_protocol: Option<StatefulProtocol>,
}

impl AppState {
    pub fn new(db: sqlx::SqlitePool, rt: tokio::runtime::Runtime, data_dir: String) -> Self {
        let db_clone = db.clone();
        let theme_name = rt
            .block_on(async move { db::queries::get_setting(&db_clone, "theme").await })
            .ok()
            .flatten()
            .and_then(|s| ThemeName::from_str(&s).ok())
            .unwrap_or(ThemeName::TokyoNight);
        let theme = Theme::from_name(theme_name);

        Self {
            running: true,
            db,
            rt,
            data_dir,
            ui: UiState::default(),
            items: Vec::new(),
            needs_load: true,
            theme,
            theme_name,
            detail_data: None,
            cover_picker: None,
            cover_protocol: None,
        }
    }

    pub fn run(
        &mut self,
        terminal: &mut Terminal<impl ratatui::backend::Backend>,
    ) -> io::Result<()> {
        while self.running {
            if self.needs_load {
                self.load_items()?;
                self.needs_load = false;
            }
            terminal.draw(|f| self.render(f))?;
            self.handle_input()?;
        }
        Ok(())
    }

    // ---- DB ----

    fn load_items(&mut self) -> io::Result<()> {
        let item_type = ITEM_TYPES[self.ui.active_tab];
        let status = if self.ui.status_filter == "all" {
            None
        } else {
            Some(self.ui.status_filter.as_str())
        };
        let search = if self.ui.search_query.is_empty() {
            None
        } else {
            Some(self.ui.search_query.as_str())
        };

        let results = self
            .rt
            .block_on(async {
                db::queries::list_items(&self.db, Some(item_type.as_str()), status, search).await
            })
            .map_err(|e| io::Error::other(e.to_string()))?;

        self.items = results
            .into_iter()
            .map(|row| ListItem {
                id: row.item.id,
                title: row.item.title,
                year: row.item.year,
                status: row
                    .user
                    .as_ref()
                    .map_or("planned".into(), |u| u.status.clone()),
                rating: row.user.as_ref().and_then(|u| u.rating),
                edition: row.edition,
                artist: row.cd_artist,
                album_type: row.cd_album_type,
                platform: row.game_platform,
                book_author: row.book_author,
            })
            .collect();

        if self.items.is_empty() {
            self.ui.selected = 0;
            self.ui.scroll = 0;
        } else if self.ui.selected >= self.items.len() {
            self.ui.selected = self.items.len() - 1;
        }
        Ok(())
    }

    // ---- Render ----

    fn render(&mut self, f: &mut Frame) {
        let area = f.area();
        match self.ui.screen {
            ActiveScreen::Library => library::render(f, &self.ui, &self.items, &self.theme, area),
            ActiveScreen::AddItem => add_item::render(f, &self.ui, &self.theme, area),
            ActiveScreen::Detail => {
                detail::render(
                    f,
                    &self.ui,
                    self.detail_data.as_ref(),
                    &self.theme,
                    area,
                    &mut self.cover_picker,
                    &mut self.cover_protocol,
                );
            }
            ActiveScreen::Help => help::render(f, &self.theme, area),
        }
    }

    // ---- Input dispatch ----

    fn handle_input(&mut self) -> io::Result<()> {
        let Ok(event) = event::read() else {
            return Ok(());
        };
        let Event::Key(key) = event else {
            return Ok(());
        };

        // Normalize Cyrillic to Latin for hotkeys only (not text input)
        let in_text = matches!(self.ui.screen, ActiveScreen::AddItem)
            || self.ui.search_active
            || self.ui.detail_rating_input;
        let code = match key.code {
            KeyCode::Char(c) => {
                if in_text {
                    KeyCode::Char(c)
                } else {
                    KeyCode::Char(latin_key(c).unwrap_or(c))
                }
            }
            other => other,
        };

        match self.ui.screen {
            ActiveScreen::Library => self.input_library(code),
            ActiveScreen::AddItem => self.input_add(code),
            ActiveScreen::Detail => self.input_detail(code),
            ActiveScreen::Help => self.input_help(code),
        }
        Ok(())
    }

    // ---- Helpers ----

    fn switch_tab(&mut self, tab: usize) {
        if self.ui.active_tab != tab {
            self.ui.active_tab = tab;
            self.ui.selected = 0;
            self.ui.scroll = 0;
            self.needs_load = true;
        }
    }

    fn cycle_filter(&mut self) {
        if self.ui.active_tab == TAB_CD {
            return; // CDs don't have status
        }
        if let Some(pos) = STATUS_FILTERS
            .iter()
            .position(|&s| s == self.ui.status_filter)
        {
            self.ui.status_filter = STATUS_FILTERS[(pos + 1) % STATUS_FILTERS.len()].into();
        }
        self.needs_load = true;
    }

    fn move_down(&mut self, n: usize) {
        if self.items.is_empty() {
            return;
        }
        let len = self.items.len();
        self.ui.selected = (self.ui.selected + n).min(len - 1);
        let visible = 20;
        if self.ui.selected >= self.ui.scroll + visible {
            self.ui.scroll = self.ui.selected.saturating_sub(visible - 1);
        }
    }

    fn move_up(&mut self, n: usize) {
        self.ui.selected = self.ui.selected.saturating_sub(n);
        if self.ui.selected < self.ui.scroll {
            self.ui.scroll = self.ui.selected;
        }
    }

    pub(super) fn next_char_boundary(s: &str, pos: usize) -> usize {
        s[pos..]
            .chars()
            .next()
            .map(|c| pos + c.len_utf8())
            .unwrap_or(pos)
    }

    pub(super) fn prev_char_boundary(s: &str, mut pos: usize) -> usize {
        if pos == 0 {
            return 0;
        }
        pos -= 1;
        while pos > 0 && !s.is_char_boundary(pos) {
            pos -= 1;
        }
        pos
    }
}
