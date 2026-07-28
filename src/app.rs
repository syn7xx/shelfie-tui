use crossterm::event::{self, Event, KeyCode};
use ratatui::{Frame, Terminal};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::io;
use std::str::FromStr;

use crate::db::{
    self,
    models::{CdDetails, GameDetails, MovieDetails},
};
use crate::provider;
use crate::tui::screens::{add_item, detail, help, library};
use crate::tui::state::{
    ActiveScreen, AddResult, DetailData, EDITIONS, ITEM_TYPES, ItemType, ListItem, PLATFORMS,
    STATUS_FILTERS, TAB_CD, TAB_GAME, TAB_MOVIE, UiState, latin_key,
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

    // ---- Input ----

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

    // ---- Library input ----

    fn input_library(&mut self, code: KeyCode) {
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
            KeyCode::Char('1') => self.switch_tab(TAB_MOVIE),
            KeyCode::Char('2') => self.switch_tab(1),
            KeyCode::Char('3') => self.switch_tab(TAB_GAME),
            KeyCode::Char('4') => self.switch_tab(TAB_CD),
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
                self.theme_name = self.theme_name.next();
                self.theme = Theme::from_name(self.theme_name);
                let name = self.theme_name.as_str().to_string();
                let db = self.db.clone();
                let _ = self
                    .rt
                    .block_on(async move { db::queries::set_setting(&db, "theme", &name).await });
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

    // ---- Add input ----

    fn input_add(&mut self, code: KeyCode) {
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
                    if self.save_from_provider(&r, self.ui.add_selected) {
                        self.ui.screen = ActiveScreen::Library;
                        self.needs_load = true;
                    }
                }
                KeyCode::Up => {
                    if self.ui.add_selected > 0 {
                        self.ui.add_selected -= 1;
                    }
                }
                KeyCode::Down if self.ui.add_selected + 1 < max => {
                    self.ui.add_selected += 1;
                }
                _ => {}
            }
            return;
        }

        match code {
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
                            if self.save_from_provider(&r, 0) {
                                self.ui.screen = ActiveScreen::Library;
                                self.needs_load = true;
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
                }
            }
            KeyCode::Down => {
                if self.ui.add_selected + 1 < self.ui.add_results.len() {
                    self.ui.add_selected += 1;
                    if self.ui.add_selected >= self.ui.add_scroll + 10 {
                        self.ui.add_scroll = self.ui.add_selected.saturating_sub(9);
                    }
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

        let results = match item_type {
            ItemType::Movie => self
                .rt
                .block_on(async { provider::film_ru::search(&query).await }),
            ItemType::Cd => self
                .rt
                .block_on(async { provider::deezer::search_albums(&query).await }),
            ItemType::Game => self
                .rt
                .block_on(async { provider::wikipedia::search_games(&query).await }),
            _ => Err(crate::error::AppError::Other("unsupported type".into())),
        };

        self.ui.add_searching = false;
        self.ui.add_searched = true;
        self.ui.add_selected = 0;
        self.ui.add_scroll = 0;

        self.ui.add_results = results
            .map(|list| {
                list.into_iter()
                    .map(|r| AddResult {
                        title: r.title,
                        year: r.year,
                        url: r.url,
                        original_title: r.original_title,
                        country: r.country,
                    })
                    .collect()
            })
            .unwrap_or_default();
    }

    fn download_cover_and_save(&self, cover_url: &str, item_id: &str, item_type: ItemType) {
        let client = match reqwest::blocking::Client::builder()
            .user_agent("shelfie-tui/0.1")
            .build()
        {
            Ok(c) => c,
            Err(_) => return,
        };
        let response = match client.get(cover_url).send() {
            Ok(r) => r,
            Err(_) => return,
        };
        let ext = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .and_then(|ct| match ct {
                s if s.contains("image/jpeg") => Some("jpg"),
                s if s.contains("image/png") => Some("png"),
                s if s.contains("image/webp") => Some("webp"),
                _ => None,
            })
            .unwrap_or("jpg");
        let bytes = match response.bytes() {
            Ok(b) => b,
            Err(_) => return,
        };
        let path = format!(
            "{}/covers/{}/{}.{}",
            self.data_dir,
            item_type.as_str(),
            item_id,
            ext
        );
        if std::fs::write(&path, &bytes).is_err() {
            return;
        }
        let db = self.db.clone();
        let id = item_id.to_string();
        let p = path.clone();
        let table = if item_type == ItemType::Cd {
            "cd_details"
        } else if item_type == ItemType::Game {
            "game_details"
        } else {
            "movie_details"
        };
        let _ = self.rt.block_on(async move {
            let query = format!("UPDATE {} SET cover_path = ?1 WHERE item_id = ?2", table);
            sqlx::query(&query).bind(&p).bind(&id).execute(&db).await
        });
    }

    fn save_from_provider(&mut self, result: &AddResult, selection: usize) -> bool {
        match ITEM_TYPES[self.ui.active_tab] {
            ItemType::Movie => self.save_movie(result, EDITIONS[selection]),
            ItemType::Cd => self.save_cd(result),
            ItemType::Game => self.save_game(result, PLATFORMS[selection]),
            _ => true,
        }
    }

    fn save_movie(&mut self, result: &AddResult, edition: &str) -> bool {
        let data = self
            .rt
            .block_on(async { provider::film_ru::get_details(&result.url).await });

        let (title, year) = match &data {
            Ok(data) => (data.title.clone(), data.year),
            Err(_) => (result.title.clone(), None),
        };

        let dup = self
            .rt
            .block_on(async { db::queries::find_duplicate_movie(&self.db, &title, year).await });
        if let Ok(Some(_)) = dup {
            self.ui.add_error = Some(format!("«{}» уже есть в библиотеке", title));
            return false;
        }

        match data {
            Ok(data) => {
                let cover_url = data.cover_url.clone();
                let result = self.rt.block_on(async {
                    db::queries::create_movie(
                        &self.db,
                        &data.title,
                        data.original_title.as_deref(),
                        data.year,
                        data.description.as_deref(),
                        &MovieDetails {
                            item_id: String::new(),
                            runtime_min: data.runtime_min,
                            countries: Some(data.countries.join(", ")),
                            genres: Some(data.genres.join(", ")),
                            edition_type: Some(edition.to_string()),
                            director: data.director.clone(),
                            cover_path: None,
                        },
                    )
                    .await
                });
                if let (Ok(item), Some(url)) = (&result, &cover_url) {
                    self.download_cover_and_save(url, &item.id, ItemType::Movie);
                }
            }
            Err(_) => {
                let _ = self.rt.block_on(async {
                    db::queries::create_movie(
                        &self.db,
                        &result.title,
                        None,
                        result.year.as_deref().and_then(|s| s.parse().ok()),
                        None,
                        &MovieDetails {
                            item_id: String::new(),
                            runtime_min: None,
                            countries: None,
                            genres: None,
                            edition_type: Some(edition.to_string()),
                            director: None,
                            cover_path: None,
                        },
                    )
                    .await
                });
            }
        }
        true
    }

    fn save_cd(&mut self, result: &AddResult) -> bool {
        let id = result
            .url
            .rsplit('/')
            .next()
            .and_then(|s| s.parse::<i64>().ok());
        let Some(id) = id else {
            return true;
        };
        let data = self
            .rt
            .block_on(async { provider::deezer::get_album_details(id).await });
        let Ok(data) = data else {
            return true;
        };
        let dup = self.rt.block_on(async {
            db::queries::find_duplicate_cd(&self.db, &data.title, data.year).await
        });
        if let Ok(Some(_)) = dup {
            self.ui.add_error = Some(format!("«{}» уже есть в библиотеке", data.title));
            return false;
        }
        let cover_url = data.cover_url.clone();
        let result = self.rt.block_on(async {
            db::queries::create_cd(
                &self.db,
                &data.title,
                None,
                data.year,
                None,
                &CdDetails {
                    item_id: String::new(),
                    artist: data.artist,
                    album_type: data.album_type,
                    label: data.label,
                    catalog_number: None,
                    cd_format: None,
                    disc_count: None,
                    genres: Some(data.genres.join(", ")),
                    countries: None,
                    deezer_id: data.deezer_id,
                    rating: None,
                    comment: None,
                    cover_path: None,
                },
            )
            .await
        });
        if let (Ok(item), Some(url)) = (&result, &cover_url) {
            self.download_cover_and_save(url, &item.id, ItemType::Cd);
        }
        true
    }

    fn save_game(&mut self, result: &AddResult, platform: &str) -> bool {
        let data = self
            .rt
            .block_on(async { provider::wikipedia::get_game_details(&result.url).await });

        let (title, _year) = match &data {
            Ok(data) => (data.title.clone(), data.year),
            Err(_) => (result.title.clone(), None),
        };

        let dup = self
            .rt
            .block_on(async { db::queries::find_duplicate_game(&self.db, &title, platform).await });
        if let Ok(Some(_)) = dup {
            self.ui.add_error = Some(format!("«{}» на {} уже есть в библиотеке", title, platform));
            return false;
        }

        match data {
            Ok(data) => {
                let cover_url = data.cover_url.clone();
                let result = self.rt.block_on(async {
                    db::queries::create_game(
                        &self.db,
                        &data.title,
                        None,
                        data.year,
                        data.description.as_deref(),
                        &GameDetails {
                            item_id: String::new(),
                            platform: Some(platform.to_string()),
                            developer: data.developer,
                            publisher: data.publisher,
                            genres: None,
                            modes: None,
                            cover_url: data.cover_url,
                            cover_path: None,
                        },
                    )
                    .await
                });
                if let (Ok(item), Some(url)) = (&result, &cover_url) {
                    self.download_cover_and_save(url, &item.id, ItemType::Game);
                }
            }
            Err(_) => {
                let _ = self.rt.block_on(async {
                    db::queries::create_game(
                        &self.db,
                        &result.title,
                        None,
                        None,
                        None,
                        &GameDetails {
                            item_id: String::new(),
                            platform: Some(platform.to_string()),
                            developer: None,
                            publisher: None,
                            genres: None,
                            modes: None,
                            cover_url: None,
                            cover_path: None,
                        },
                    )
                    .await
                });
            }
        }
        true
    }

    // ---- Detail input ----

    fn input_detail(&mut self, code: KeyCode) {
        if self.ui.detail_delete_confirm {
            match code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    let id = self.ui.detail_id.clone();
                    // Delete cover file from disk if it exists
                    if let Some(ref cover_path) = self
                        .detail_data
                        .as_ref()
                        .and_then(|d| d.cover_path.as_ref())
                    {
                        let _ = std::fs::remove_file(cover_path);
                    }
                    let _ = self
                        .rt
                        .block_on(async { db::queries::delete_item(&self.db, &id).await });
                    self.ui.screen = ActiveScreen::Library;
                    self.needs_load = true;
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.ui.detail_delete_confirm = false;
                }
                _ => {}
            }
            return;
        }

        if self.ui.detail_rating_input {
            match code {
                KeyCode::Esc => {
                    self.ui.detail_rating_input = false;
                    self.ui.detail_rating_val.clear();
                }
                KeyCode::Enter => {
                    if let Ok(r) = self.ui.detail_rating_val.parse::<i32>() {
                        let id = self.ui.detail_id.clone();
                        let rating = if r > 0 && r <= 10 { Some(r) } else { None };
                        let _ = self.rt.block_on(async {
                            db::queries::update_user_rating(&self.db, &id, rating).await
                        });
                        self.load_detail_data(&id);
                        self.needs_load = true;
                    }
                    self.ui.detail_rating_input = false;
                    self.ui.detail_rating_val.clear();
                }
                KeyCode::Backspace => {
                    self.ui.detail_rating_val.pop();
                }
                KeyCode::Char(c) if c.is_ascii_digit() && self.ui.detail_rating_val.len() < 2 => {
                    self.ui.detail_rating_val.push(c);
                }
                _ => {}
            }
            return;
        }

        match code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.ui.screen = ActiveScreen::Library;
                self.needs_load = true;
            }
            KeyCode::Char('s') => {
                if self.ui.active_tab == TAB_CD {
                    return; // CDs don't have status
                }
                let id = self.ui.detail_id.clone();
                if let Some(item) = self.items.iter().find(|i| i.id == id) {
                    let new_status = match item.status.as_str() {
                        "planned" => "in_progress",
                        "in_progress" => "done",
                        "done" => "dropped",
                        _ => "planned",
                    };
                    let sid = id.clone();
                    let s = new_status.to_string();
                    let _ = self.rt.block_on(async {
                        db::queries::update_user_status(&self.db, &sid, &s).await
                    });
                    self.load_detail_data(&sid);
                    self.needs_load = true;
                }
            }
            KeyCode::Char('r') => {
                self.ui.detail_rating_input = true;
                self.ui.detail_rating_val.clear();
            }
            KeyCode::Char('d') => {
                self.ui.detail_delete_confirm = true;
            }
            _ => {}
        }
    }

    fn input_help(&mut self, _code: KeyCode) {
        self.ui.screen = ActiveScreen::Library;
        self.needs_load = true;
    }

    fn load_detail_data(&mut self, id: &str) {
        let item = self
            .rt
            .block_on(async { db::queries::get_item(&self.db, id).await })
            .ok()
            .flatten();
        let user = self
            .rt
            .block_on(async { db::queries::get_user_item(&self.db, id).await })
            .ok()
            .flatten();

        // Load only the relevant detail table based on item type
        let movie = if item.as_ref().is_some_and(|i| i.item_type == "movie") {
            self.rt
                .block_on(async { db::queries::get_movie_details(&self.db, id).await })
                .ok()
                .flatten()
        } else {
            None
        };
        let cd = if item.as_ref().is_some_and(|i| i.item_type == "cd") {
            self.rt
                .block_on(async { db::queries::get_cd_details(&self.db, id).await })
                .ok()
                .flatten()
        } else {
            None
        };
        let game = if item.as_ref().is_some_and(|i| i.item_type == "game") {
            self.rt
                .block_on(async { db::queries::get_game_details(&self.db, id).await })
                .ok()
                .flatten()
        } else {
            None
        };

        self.detail_data = item.map(|li| {
            let item_type = ItemType::from_str(&li.item_type).unwrap_or(ItemType::Movie);
            DetailData {
                title: li.title,
                year: li.year,
                status: user.as_ref().map_or("planned".into(), |u| u.status.clone()),
                rating: user.as_ref().and_then(|u| u.rating),
                description: li.description,
                runtime: movie.as_ref().and_then(|m| m.runtime_min),
                countries: movie
                    .as_ref()
                    .and_then(|m| m.countries.clone())
                    .unwrap_or_default(),
                genres: movie
                    .as_ref()
                    .and_then(|m| m.genres.clone())
                    .unwrap_or_default(),
                director: movie.as_ref().and_then(|m| m.director.clone()),
                edition: movie.as_ref().and_then(|m| m.edition_type.clone()),
                item_type,
                cd_artist: cd.as_ref().and_then(|c| c.artist.clone()),
                cd_album_type: cd.as_ref().and_then(|c| c.album_type.clone()),
                cd_label: cd.as_ref().and_then(|c| c.label.clone()),
                cd_format: cd.as_ref().and_then(|c| c.cd_format.clone()),
                cd_genres: cd.as_ref().and_then(|c| c.genres.clone()),
                game_platform: game.as_ref().and_then(|g| g.platform.clone()),
                game_developer: game.as_ref().and_then(|g| g.developer.clone()),
                game_publisher: game.as_ref().and_then(|g| g.publisher.clone()),
                cover_path: movie
                    .as_ref()
                    .and_then(|m| m.cover_path.clone())
                    .or_else(|| cd.as_ref().and_then(|c| c.cover_path.clone()))
                    .or_else(|| game.as_ref().and_then(|g| g.cover_path.clone())),
            }
        });

        // Initialize cover picker for image rendering
        if self.cover_picker.is_none() {
            self.cover_picker =
                Some(Picker::from_query_stdio().unwrap_or_else(|_| Picker::from_fontsize((7, 14))));
        }

        // Load cover image if available
        self.cover_protocol = self
            .detail_data
            .as_ref()
            .and_then(|d| d.cover_path.as_ref())
            .and_then(|cover_path| {
                let path = std::path::Path::new(cover_path);
                if !path.exists() {
                    return None;
                }
                let reader = image::ImageReader::open(cover_path).ok()?;
                let img = reader.decode().ok()?;
                self.cover_picker
                    .as_ref()
                    .map(|picker| picker.new_resize_protocol(img))
            });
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

    fn next_char_boundary(s: &str, pos: usize) -> usize {
        s[pos..]
            .chars()
            .next()
            .map(|c| pos + c.len_utf8())
            .unwrap_or(pos)
    }

    fn prev_char_boundary(s: &str, mut pos: usize) -> usize {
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
