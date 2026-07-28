mod cd;
mod game;
mod movie;

use crate::tui::state::{TAB_CD, TAB_GAME, TAB_MOVIE, UiState};
use crate::tui::theme::Theme;
use ratatui::{Frame, layout::Rect};

pub fn render(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    // Edition picker (movies only)
    if state.add_pending.is_some() {
        movie::render_edition_picker(f, state, theme, area);
        return;
    }

    // Dispatch to type-specific add screen
    match state.active_tab {
        TAB_MOVIE => movie::render(f, state, theme, area),
        1 => {}
        TAB_GAME => game::render(f, state, theme, area),
        TAB_CD => cd::render(f, state, theme, area),
        _ => {}
    }
}
