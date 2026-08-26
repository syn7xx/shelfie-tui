use ratatui::{Frame, layout::Rect};

use crate::config::Config;
use crate::i18n::{self, Message};
use crate::tui::state::UiState;
use crate::tui::theme::Theme;

use super::render_options;

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect, config: &Config) {
    let path_label = if state.backup_editing {
        format!("{}_", state.backup_edit_val)
    } else {
        state.backup_path.clone()
    };

    let options = [
        (
            i18n::t(config.language, Message::OptionBackupPath).to_string(),
            path_label,
        ),
        (
            i18n::t(config.language, Message::OptionExport).to_string(),
            String::new(),
        ),
        (
            i18n::t(config.language, Message::OptionImport).to_string(),
            String::new(),
        ),
    ];

    render_options(f, state, theme, area, &options);
}
