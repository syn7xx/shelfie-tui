use crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::{Frame, Terminal};
use std::io;

use crate::db;
use crate::tui::screens::library;
use crate::tui::state::{ActiveScreen, ListItem, UiState, ITEM_TYPES, STATUS_FILTERS};
use crate::tui::theme::Theme;

pub struct AppState {
    pub running: bool,
    pub db: sqlx::SqlitePool,
    pub rt: tokio::runtime::Runtime,
    pub ui: UiState,
    pub items: Vec<ListItem>,
    pub needs_load: bool,
    pub theme: Theme,
}

impl AppState {
    pub fn new(db: sqlx::SqlitePool, rt: tokio::runtime::Runtime) -> Self {
        Self {
            running: true,
            db,
            rt,
            ui: UiState::default(),
            items: Vec::new(),
            needs_load: true,
            theme: Theme::default(),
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

    // ---- Data loading ----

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
                db::queries::list_items(&self.db, Some(item_type), status, search).await
            })
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;

        self.items = results
            .into_iter()
            .map(|(item, user)| ListItem {
                id: item.id,
                title: item.title,
                year: item.year,
                status: user.as_ref().map_or("planned".into(), |u| u.status.clone()),
                rating: user.and_then(|u| u.rating),
            })
            .collect();

        // Clamp selected index
        if self.items.is_empty() {
            self.ui.selected = 0;
            self.ui.scroll = 0;
        } else if self.ui.selected >= self.items.len() {
            self.ui.selected = self.items.len() - 1;
        }

        Ok(())
    }

    // ---- Rendering ----

    fn render(&self, f: &mut Frame) {
        let area = f.area();
        match &self.ui.screen {
            ActiveScreen::Library => {
                library::render(f, &self.ui, &self.items, &self.theme, area);
            }
            ActiveScreen::Detail(_) => {
                library::render(f, &self.ui, &self.items, &self.theme, area);
            }
        }
    }

    // ---- Input handling ----

    fn handle_input(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()? {
            match &self.ui.screen {
                ActiveScreen::Library => self.handle_library_input(key),
                _ => {
                    if key.code == KeyCode::Esc || key.code == KeyCode::Char('q') {
                        self.ui.screen = ActiveScreen::Library;
                        self.needs_load = true;
                    }
                }
            }
        }
        Ok(())
    }

    fn handle_library_input(&mut self, key: KeyEvent) {
        // Search mode
        if self.ui.search_active {
            match key.code {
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

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,

            // Tabs 1-4
            KeyCode::Char('1') => self.switch_tab(0),
            KeyCode::Char('2') => self.switch_tab(1),
            KeyCode::Char('3') => self.switch_tab(2),
            KeyCode::Char('4') => self.switch_tab(3),

            // Navigation
            KeyCode::Char('j') | KeyCode::Down => self.move_down(1),
            KeyCode::Char('k') | KeyCode::Up => self.move_up(1),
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

            // Actions
            KeyCode::Char('/') => self.ui.search_active = true,
            KeyCode::Char('f') => self.cycle_filter(),
            KeyCode::Char('F') => {
                self.ui.status_filter = "all".into();
                self.needs_load = true;
            }
            KeyCode::Char('a') => {
                // Phase 1.4
            }
            KeyCode::Char('d') => {
                // Phase 1.5
            }
            KeyCode::Enter => {
                // Phase 1.5
            }

            _ => {}
        }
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
        if let Some(pos) = STATUS_FILTERS
            .iter()
            .position(|&s| s == self.ui.status_filter)
        {
            let next = (pos + 1) % STATUS_FILTERS.len();
            self.ui.status_filter = STATUS_FILTERS[next].into();
        }
        self.needs_load = true;
    }

    fn move_down(&mut self, n: usize) {
        if self.items.is_empty() {
            return;
        }
        let len = self.items.len();
        self.ui.selected = (self.ui.selected + n).min(len - 1);

        let visible = 20usize;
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
}
