mod input_add;
mod input_detail;
mod input_form;
mod input_library;
mod input_picker;
mod input_settings;

use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use ratatui::{
    Frame, Terminal,
    layout::Rect,
    style::Style,
    widgets::{Block, BorderType, Borders, Paragraph},
};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::io;
#[cfg(unix)]
use std::io::IsTerminal;
use std::str::FromStr;
use std::time::Duration;

use crate::config::Config;
use crate::db;
use crate::tui::screens::{add_item, cover_picker, detail, help, item_form, library, settings};
use crate::tui::state::{
    ActiveScreen, ClickTarget, DetailData, ITEM_TYPES, ListItem, Notification, NotificationLevel,
    STATUS_FILTERS, TAB_CD, UiState, latin_key,
};
use crate::tui::theme::{Theme, ThemeName};

/// Render a floating toast notification in the top-right corner.
fn render_toast(f: &mut Frame, notification: &Notification, area: Rect, theme: &Theme) {
    let (icon, color) = match notification.level {
        NotificationLevel::Success => ("✓", theme.status_done),
        NotificationLevel::Warning => ("⚠", theme.status_in_progress),
        NotificationLevel::Error => ("✗", theme.error),
    };

    let text = format!(" {} {}  ", icon, notification.message);
    let width = (text.chars().count() as u16 + 2).min(60);
    let toast_area = Rect {
        x: area.width.saturating_sub(width),
        y: 0,
        width,
        height: 3,
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(color));
    let inner = block.inner(toast_area);
    f.render_widget(block, toast_area);
    f.render_widget(
        Paragraph::new(text).style(Style::default().fg(color)),
        inner,
    );
}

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
    /// Preview of the file highlighted in the cover browser.
    pub picker_protocol: Option<StatefulProtocol>,
    pub picker_preview_path: Option<std::path::PathBuf>,
    pub notification: Option<Notification>,
    pub config: Config,
    /// Dynamic visible row count computed from terminal height during render.
    visible_rows: usize,
}

impl AppState {
    pub fn new(
        db: sqlx::SqlitePool,
        rt: tokio::runtime::Runtime,
        data_dir: String,
        config: Config,
    ) -> Self {
        let theme_name = ThemeName::from_str(&config.theme).unwrap_or(ThemeName::TokyoNight);
        let theme = Theme::from_name(theme_name);

        Self {
            running: true,
            db,
            rt,
            data_dir,
            ui: UiState {
                locale: config.language,
                active_tab: config.tabs.visible_indices()[0],
                ..UiState::default()
            },
            items: Vec::new(),
            needs_load: true,
            theme,
            theme_name,
            detail_data: None,
            cover_picker: None,
            cover_protocol: None,
            picker_protocol: None,
            picker_preview_path: None,
            notification: None,
            config,
            visible_rows: 20,
        }
    }

    pub fn notify(&mut self, message: impl Into<String>, level: NotificationLevel) {
        self.notification = Some(Notification {
            message: message.into(),
            level,
            created_at: std::time::Instant::now(),
        });
    }

    pub fn run(
        &mut self,
        terminal: &mut Terminal<impl ratatui::backend::Backend>,
    ) -> io::Result<()> {
        spawn_tty_watchdog()?;

        let mut dirty = true;
        while self.running {
            if self.needs_load {
                self.load_items()?;
                self.needs_load = false;
                dirty = true;
            }
            if dirty {
                terminal.draw(|f| self.render(f))?;
                dirty = false;
            }
            if self.handle_input()? {
                dirty = true;
            } else if self.notification.is_some() {
                // A toast may expire while idle; redraw so it gets cleared.
                dirty = true;
            }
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
        // Clear previous click regions; each screen re-populates them.
        self.ui.click_regions.clear();

        let area = f.area();
        if self.ui.file_picker.is_some() {
            self.sync_picker_preview();
        }
        // Compute how many list rows fit on screen (same formula as in library::render_table).
        // area.height minus: header(3) + status_bar(1) + table overhead(4: borders+header+scrollbar)
        self.visible_rows = (area.height as usize).saturating_sub(8).max(1);
        match self.ui.screen {
            ActiveScreen::Library => library::render(
                f,
                &mut self.ui,
                &self.items,
                &self.theme,
                area,
                &self.config,
            ),
            ActiveScreen::AddItem => add_item::render(f, &mut self.ui, &self.theme, area),
            ActiveScreen::EditItem => item_form::render(f, &mut self.ui, &self.theme, area),
            ActiveScreen::Detail => {
                detail::render(
                    f,
                    &mut self.ui,
                    self.detail_data.as_ref(),
                    &self.theme,
                    area,
                    &mut self.cover_picker,
                    &mut self.cover_protocol,
                );
            }
            ActiveScreen::Help => help::render(f, &mut self.ui, &self.theme, area),
            ActiveScreen::Settings => {
                settings::render(f, &mut self.ui, &self.theme, area, &self.config)
            }
        }

        // Cover file browser overlay (drawn above the form it was opened from).
        if self.ui.file_picker.is_some() {
            cover_picker::render(
                f,
                &mut self.ui,
                &self.theme,
                area,
                &mut self.picker_protocol,
            );
        }

        // Toast notification overlay
        let expired = self
            .notification
            .as_ref()
            .map(|n| n.created_at.elapsed() >= Duration::from_secs(2))
            .unwrap_or(false);
        if expired {
            self.notification = None;
        } else if let Some(ref n) = self.notification {
            render_toast(f, n, area, &self.theme);
        }
    }

    // ---- Input dispatch ----

    /// Wait for a terminal event. Returns `true` when an event was consumed
    /// and the screen needs to be redrawn.
    fn handle_input(&mut self) -> io::Result<bool> {
        if !event::poll(Duration::from_millis(200))? {
            return Ok(false);
        }
        let event = event::read()?;

        match event {
            Event::Key(key) => self.dispatch_key(key),
            Event::Mouse(mouse) => self.dispatch_mouse(mouse),
            _ => {}
        }
        Ok(true)
    }

    fn dispatch_key(&mut self, key: crossterm::event::KeyEvent) {
        // On Windows crossterm reports both press and release events; handle a key
        // once per physical press (Unix only reports presses unless enhanced
        // keyboard reporting is enabled).
        if key.kind == crossterm::event::KeyEventKind::Release {
            return;
        }

        // Normalize Cyrillic to Latin for hotkeys only (not text input)
        let in_text = matches!(
            self.ui.screen,
            ActiveScreen::AddItem | ActiveScreen::EditItem
        ) || self.ui.search_active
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

        if self.ui.file_picker.is_some() {
            self.input_cover_picker(code);
            return;
        }

        match self.ui.screen {
            ActiveScreen::Library => self.input_library(code),
            ActiveScreen::AddItem => self.input_add(code),
            ActiveScreen::EditItem => self.input_edit(code),
            ActiveScreen::Detail => self.input_detail(code),
            ActiveScreen::Help => self.input_help(code),
            ActiveScreen::Settings => self.input_settings(code),
        }
    }

    fn dispatch_mouse(&mut self, mouse: crossterm::event::MouseEvent) {
        let col = mouse.column;
        let row = mouse.row;

        // The cover browser captures all mouse input while it is open.
        if self.ui.file_picker.is_some() {
            match mouse.kind {
                MouseEventKind::ScrollDown => self.input_cover_picker(KeyCode::Down),
                MouseEventKind::ScrollUp => self.input_cover_picker(KeyCode::Up),
                MouseEventKind::Down(MouseButton::Left) => {
                    let target = self
                        .ui
                        .click_regions
                        .iter()
                        .rev()
                        .find(|r| point_in_rect(col, row, &r.area))
                        .map(|r| r.target.clone());
                    self.input_cover_picker_mouse(target);
                }
                _ => {}
            }
            return;
        }

        // Track tab hover on mouse move / drag
        if matches!(mouse.kind, MouseEventKind::Moved | MouseEventKind::Drag(_)) {
            self.ui.hovered_tab = self
                .ui
                .click_regions
                .iter()
                .find(|r| {
                    matches!(r.target, ClickTarget::Tab(_)) && point_in_rect(col, row, &r.area)
                })
                .and_then(|r| match r.target {
                    ClickTarget::Tab(i) => Some(i),
                    _ => None,
                });
            return;
        }

        // Handle scroll events (library list + add_item results)
        if mouse.kind == MouseEventKind::ScrollDown {
            if self.ui.screen == ActiveScreen::Library {
                self.move_down(3);
            } else if self.ui.screen == ActiveScreen::AddItem && self.ui.add_pending.is_none() {
                let len = self.ui.add_results.len();
                if len > 0 && self.ui.add_selected + 1 < len {
                    self.ui.add_selected += 1;
                    if self.ui.add_selected >= self.ui.add_scroll + self.visible_rows {
                        self.ui.add_scroll = self
                            .ui
                            .add_selected
                            .saturating_sub(self.visible_rows.saturating_sub(1));
                    }
                }
            }
            return;
        }
        if mouse.kind == MouseEventKind::ScrollUp {
            if self.ui.screen == ActiveScreen::Library {
                self.move_up(3);
            } else if self.ui.screen == ActiveScreen::AddItem
                && self.ui.add_pending.is_none()
                && self.ui.add_selected > 0
            {
                self.ui.add_selected -= 1;
                if self.ui.add_selected < self.ui.add_scroll {
                    self.ui.add_scroll = self.ui.add_selected;
                }
            }
            return;
        }

        // Only handle left clicks
        if !matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
            return;
        }

        // Find the first click region that contains this point.
        // Regions added later (on top) take priority, so iterate in reverse.
        let target = self
            .ui
            .click_regions
            .iter()
            .rev()
            .find(|r| point_in_rect(col, row, &r.area))
            .map(|r| r.target.clone());

        match self.ui.screen {
            ActiveScreen::Library => self.input_library_mouse(target),
            ActiveScreen::AddItem => self.input_add_mouse(target),
            ActiveScreen::EditItem => self.input_form_mouse(target),
            ActiveScreen::Detail => self.input_detail_mouse(target),
            ActiveScreen::Help => self.input_help_mouse(target),
            ActiveScreen::Settings => self.input_settings_mouse(target),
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

    /// Cycle the active tab to the next/previous *visible* tab, wrapping around.
    fn cycle_tab(&mut self, forward: bool) {
        let visible = self.config.tabs.visible_indices();
        let pos = visible
            .iter()
            .position(|&t| t == self.ui.active_tab)
            .unwrap_or(0);
        let offset = if forward {
            (pos + 1) % visible.len()
        } else {
            (pos + visible.len() - 1) % visible.len()
        };
        self.switch_tab(visible[offset]);
    }

    /// Ensure the active tab is still visible after tabs are toggled in settings.
    /// Falls back to the first visible tab and reloads when the current tab was hidden.
    fn ensure_active_tab_visible(&mut self) {
        let visible = self.config.tabs.visible_indices();
        if !visible.contains(&self.ui.active_tab) {
            self.switch_tab(visible[0]);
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
        let visible = self.visible_rows;
        if self.ui.selected + n >= len {
            self.ui.selected = 0;
            self.ui.scroll = 0;
        } else {
            self.ui.selected += n;
            if self.ui.selected >= self.ui.scroll + visible {
                self.ui.scroll = self.ui.selected.saturating_sub(visible - 1);
            }
        }
    }

    fn move_up(&mut self, n: usize) {
        if self.items.is_empty() {
            return;
        }
        let len = self.items.len();
        let visible = self.visible_rows;
        if self.ui.selected < n {
            self.ui.selected = len - 1;
            self.ui.scroll = len.saturating_sub(visible);
        } else {
            self.ui.selected -= n;
            if self.ui.selected < self.ui.scroll {
                self.ui.scroll = self.ui.selected;
            }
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

/// Spawn a watchdog thread that exits the process once the input terminal
/// disappears.
///
/// When the controlling pty is closed (parent terminal or session died),
/// crossterm's input poller can spin forever on the dead fd and never return
/// control to the UI loop, so the loop itself can't notice the hang-up. The
/// watchdog checks the terminal from a separate thread and terminates the
/// process so it can't keep burning a CPU core in the background.
#[cfg(unix)]
fn spawn_tty_watchdog() -> io::Result<()> {
    let stdin_was_tty = io::stdin().is_terminal();
    std::thread::Builder::new()
        .name("tty-watchdog".into())
        .spawn(move || {
            while input_terminal_alive(stdin_was_tty) {
                std::thread::sleep(Duration::from_millis(500));
            }
            log::warn!("input terminal was closed, exiting");
            // The UI loop may be stuck inside a blocking crossterm call, so
            // there is no cooperative way to stop it.
            std::process::exit(0);
        })?;
    Ok(())
}

#[cfg(not(unix))]
fn spawn_tty_watchdog() -> io::Result<()> {
    Ok(())
}

/// Best-effort check that the terminal we read input from is still usable.
///
/// When the controlling pty is closed, the kernel returns EOF from reads and
/// marks the fd as hung up; the tty then stops being reported as a terminal.
/// crossterm doesn't surface that condition as an error, so we check for it
/// ourselves.
#[cfg(unix)]
fn input_terminal_alive(stdin_was_tty: bool) -> bool {
    if stdin_was_tty {
        io::stdin().is_terminal()
    } else {
        // crossterm falls back to /dev/tty when stdin is not a terminal.
        std::fs::OpenOptions::new()
            .read(true)
            .open("/dev/tty")
            .is_ok()
    }
}

/// Check whether a terminal point (col, row) falls inside a rectangle.
fn point_in_rect(col: u16, row: u16, rect: &Rect) -> bool {
    col >= rect.left() && col < rect.right() && row >= rect.top() && row < rect.bottom()
}
