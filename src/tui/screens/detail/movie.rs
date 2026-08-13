use ratatui::{
    layout::Constraint,
    text::{Line, Span},
};

use crate::i18n::{self, Message};
use crate::tui::state::{DetailData, UiState};
use crate::tui::theme::Theme;

use super::helpers;

/// Build content lines for movie detail view.
pub fn build_content(
    d: &DetailData,
    state: &UiState,
    theme: &Theme,
    inner_width: usize,
) -> Vec<(Constraint, Line<'static>)> {
    let mut lines: Vec<(Constraint, Line)> = vec![
        // Title
        helpers::title_line(d, theme),
        // Year · Country · Genres
        subline(d, theme),
        // Spacer
        helpers::spacer(),
        // -- Статус --
        helpers::section_header(i18n::t(state.locale, Message::SectionStatus), theme),
        helpers::status_line(d, state, theme),
    ];
    if let Some(ref ed) = d.edition {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(ed.clone(), theme.muted_style())),
        ));
    }

    // Spacer
    lines.push(helpers::spacer());

    // -- Информация --
    lines.push(helpers::section_header(
        i18n::t(state.locale, Message::SectionInfo),
        theme,
    ));
    helpers::append_description(&mut lines, d, theme, inner_width);

    // Spacer
    lines.push(helpers::spacer());

    // ⏱ runtime + 🎬 director
    lines.push((
        Constraint::Length(1),
        Line::from(vec![
            Span::styled(
                format!(
                    "⏱ {}",
                    d.runtime.map_or("-".into(), |r| {
                        i18n::fmt(state.locale, Message::DetailRuntime, &r.to_string())
                    })
                ),
                theme.muted_style(),
            ),
            Span::styled("    ", theme.muted_style()),
            Span::styled(
                format!("🎬 {}", d.director.as_deref().unwrap_or("-")),
                theme.muted_style(),
            ),
        ]),
    ));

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

fn subline(d: &DetailData, theme: &Theme) -> (Constraint, Line<'static>) {
    let mut parts: Vec<Span> = Vec::new();
    if let Some(y) = d.year {
        parts.push(Span::styled(y.to_string(), theme.muted_style()));
        parts.push(Span::styled(" · ", theme.muted_style()));
    }
    if !d.countries.is_empty() {
        parts.push(Span::styled(d.countries.clone(), theme.muted_style()));
        parts.push(Span::styled(" · ", theme.muted_style()));
    }
    if !d.genres.is_empty() {
        parts.push(Span::styled(d.genres.clone(), theme.muted_style()));
    }
    if parts.is_empty() {
        parts.push(Span::styled("-", theme.muted_style()));
    }
    (Constraint::Length(1), Line::from(parts))
}
