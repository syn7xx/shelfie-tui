use ratatui::{
    layout::Constraint,
    text::{Line, Span},
};

use crate::i18n::{self, Message};
use crate::tui::state::{DetailData, UiState};
use crate::tui::theme::Theme;

use super::helpers;

/// Build content lines for game detail view.
pub fn build_content(
    d: &DetailData,
    state: &UiState,
    theme: &Theme,
    inner_width: usize,
) -> Vec<(Constraint, Line<'static>)> {
    let mut lines: Vec<(Constraint, Line)> = Vec::new();

    // Title
    lines.push(helpers::title_line(d, theme));

    // Platform
    if let Some(ref platform) = d.game_platform {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("🎮 {}", platform),
                theme.muted_style(),
            )),
        ));
    }
    // Developer
    if let Some(ref dev) = d.game_developer {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(format!("👨‍💻 {}", dev), theme.muted_style())),
        ));
    }
    // Publisher
    if let Some(ref pub_) = d.game_publisher {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(format!("🏢 {}", pub_), theme.muted_style())),
        ));
    }

    // Spacer
    lines.push(helpers::spacer());

    // -- Статус --
    lines.push(helpers::section_header(
        i18n::t(state.locale, Message::SectionStatus),
        theme,
    ));
    lines.push(helpers::status_line(d, state, theme));

    // Spacer
    lines.push(helpers::spacer());

    helpers::append_description(&mut lines, d, theme, inner_width);

    // Spacer
    lines.push(helpers::spacer());

    // Footer hints
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled(
            i18n::t(state.locale, Message::DetailFooterStatus),
            theme.muted_style(),
        )),
    ));

    lines
}
