use ratatui::{Frame, layout::Rect};

use crate::config::Config;
use crate::i18n::{self, Message};
use crate::tui::state::{ITEM_TYPES, UiState};
use crate::tui::theme::Theme;

use super::render_options;

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect, config: &Config) {
    let options: Vec<(String, String)> = ITEM_TYPES
        .iter()
        .map(|item_type| {
            let label = i18n::item_label(config.language, *item_type).to_string();
            let value = if config.tabs.get(*item_type) {
                i18n::t(config.language, Message::On)
            } else {
                i18n::t(config.language, Message::Off)
            };
            (label, value.to_string())
        })
        .collect();

    render_options(f, state, theme, area, &options);
}
