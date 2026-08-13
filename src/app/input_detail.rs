use std::str::FromStr;

use crossterm::event::KeyCode;
use ratatui_image::picker::Picker;

use crate::db;
use crate::i18n::{self, Message};
use crate::tui::state::{
    ActiveScreen, ClickTarget, DetailData, ItemType, NotificationLevel, TAB_CD,
};

use super::AppState;

impl AppState {
    pub(super) fn input_detail_mouse(&mut self, target: Option<ClickTarget>) {
        if self.ui.detail_delete_confirm {
            match target {
                Some(ClickTarget::ConfirmDelete) => self.do_delete_current_item(),
                Some(ClickTarget::CancelDelete | ClickTarget::Close) => {
                    self.ui.detail_delete_confirm = false;
                }
                _ => {}
            }
            return;
        }

        if self.ui.detail_rating_input {
            if let Some(ClickTarget::Close) = target {
                self.ui.detail_rating_input = false;
                self.ui.detail_rating_val.clear();
            }
            return;
        }

        if let Some(ClickTarget::Close) = target {
            self.ui.screen = ActiveScreen::Library;
            self.needs_load = true;
        }
    }

    pub(super) fn input_detail(&mut self, code: KeyCode) {
        if self.ui.detail_delete_confirm {
            match code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.do_delete_current_item();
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

    pub(super) fn input_help(&mut self, _code: KeyCode) {
        self.ui.screen = ActiveScreen::Library;
        self.needs_load = true;
    }

    pub(super) fn input_help_mouse(&mut self, _target: Option<ClickTarget>) {
        self.ui.screen = ActiveScreen::Library;
        self.needs_load = true;
    }

    fn do_delete_current_item(&mut self) {
        let id = self.ui.detail_id.clone();
        let title = self
            .detail_data
            .as_ref()
            .map(|d| d.title.clone())
            .unwrap_or_default();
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
        self.notify(
            i18n::fmt(self.config.language, Message::ToastDeleted, &title),
            NotificationLevel::Warning,
        );
        self.ui.screen = ActiveScreen::Library;
        self.needs_load = true;
    }

    pub(super) fn load_detail_data(&mut self, id: &str) {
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
        let book = if item.as_ref().is_some_and(|i| i.item_type == "book") {
            self.rt
                .block_on(async { db::queries::get_book_details(&self.db, id).await })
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
                book_author: book.as_ref().and_then(|b| b.author.clone()),
                book_publisher: book.as_ref().and_then(|b| b.publisher.clone()),
                book_isbn: book.as_ref().and_then(|b| b.isbn.clone()),
                book_pages: book.as_ref().and_then(|b| b.pages),
                book_genres: book.as_ref().and_then(|b| b.genres.clone()),
                cover_path: movie
                    .as_ref()
                    .and_then(|m| m.cover_path.clone())
                    .or_else(|| cd.as_ref().and_then(|c| c.cover_path.clone()))
                    .or_else(|| game.as_ref().and_then(|g| g.cover_path.clone()))
                    .or_else(|| book.as_ref().and_then(|b| b.cover_path.clone())),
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
}
