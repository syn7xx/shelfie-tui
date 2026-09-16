mod book;
mod cd;
mod movie;

use crate::i18n::{self, Message};
use crate::tui::state::{AddMode, TAB_BOOK, TAB_CD, TAB_GAME, TAB_MOVIE, UiState};
use crate::tui::theme::Theme;
use ratatui::{Frame, layout::Rect};

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect) {
    // Offline / manual entry mode
    if state.add_mode == AddMode::Manual {
        super::item_form::render(f, state, theme, area);
        return;
    }

    // Edition / platform picker
    if state.add_pending.is_some() {
        if state.active_tab == TAB_GAME {
            movie::render_picker(
                f,
                state,
                theme,
                area,
                i18n::t(state.locale, Message::AddPlatformTitle),
                &crate::tui::state::PLATFORMS,
            );
        } else {
            movie::render_picker(
                f,
                state,
                theme,
                area,
                i18n::t(state.locale, Message::AddEditionTitle),
                &crate::tui::state::EDITIONS,
            );
        }
        return;
    }

    // Dispatch to type-specific add screen
    match state.active_tab {
        TAB_MOVIE => movie::render(f, state, theme, area),
        TAB_GAME => movie::render(f, state, theme, area),
        TAB_BOOK => book::render(f, state, theme, area),
        TAB_CD => cd::render(f, state, theme, area),
        _ => {}
    }
}
