use ratatui::{Frame, layout::Rect};

use crate::config::Config;
use crate::i18n::{self, Message};
use crate::tui::state::{ITEM_TYPES, UiState};
use crate::tui::theme::Theme;

use super::render_options;

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect, config: &Config) {
    let mut options: Vec<(String, String)> = ITEM_TYPES
        .iter()
        .map(|item_type| {
            let label = i18n::item_label(config.language, *item_type).to_string();
            let value = config.providers.get(*item_type).as_str().to_string();
            (label, value)
        })
        .collect();

    let key_label = if state.settings_editing_key {
        format!("{}_", state.settings_key_val)
    } else if config.tmdb.api_key.is_empty() {
        i18n::t(config.language, Message::NotSet).to_string()
    } else {
        "••••".to_string()
    };
    options.push((
        i18n::t(config.language, Message::TmdbApiKey).to_string(),
        key_label.to_string(),
    ));

    render_options(f, state, theme, area, &options);
}
