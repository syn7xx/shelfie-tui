use std::str::FromStr;

use ratatui::{Frame, layout::Rect};

use crate::config::Config;
use crate::i18n::{self, Message};
use crate::tui::state::UiState;
use crate::tui::theme::{Theme, ThemeName};

use super::render_options;

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect, config: &Config) {
    let theme_label = match ThemeName::from_str(&config.theme).unwrap_or(ThemeName::TokyoNight) {
        ThemeName::TokyoNight => "Tokyo Night",
        ThemeName::Catppuccin => "Catppuccin",
        ThemeName::Dracula => "Dracula",
    };
    let language_label = config.language.self_name();

    let options = [
        (
            i18n::t(config.language, Message::OptionTheme).to_string(),
            theme_label.to_string(),
        ),
        (
            i18n::t(config.language, Message::OptionLanguage).to_string(),
            language_label.to_string(),
        ),
    ];

    render_options(f, state, theme, area, &options);
}
