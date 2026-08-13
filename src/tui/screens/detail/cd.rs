use ratatui::{
    layout::Constraint,
    style::Style,
    text::{Line, Span},
};

use crate::i18n::{self, Message};
use crate::tui::state::{DetailData, UiState};
use crate::tui::theme::Theme;

use super::helpers;

/// Build content lines for CD/music detail view.
pub fn build_content(
    d: &DetailData,
    state: &UiState,
    theme: &Theme,
    inner_width: usize,
) -> Vec<(Constraint, Line<'static>)> {
    let mut lines: Vec<(Constraint, Line)> = vec![
        // Title
        helpers::title_line(d, theme),
        // Artist · Year · Album Type
        cd_subline(d, theme),
        // Spacer
        helpers::spacer(),
        // -- Информация --
        helpers::section_header(i18n::t(state.locale, Message::SectionInfo), theme),
    ];
    if let Some(ref label) = d.cd_label {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailLabel, label),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref fmt) = d.cd_format {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailFormat, fmt),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref r#gen) = d.cd_genres {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailGenres, r#gen),
                theme.muted_style(),
            )),
        ));
    }

    helpers::append_description(&mut lines, d, theme, inner_width);

    // Spacer
    lines.push(helpers::spacer());

    // Rating (no status)
    let cd_rating = if state.detail_rating_input {
        Line::from(Span::styled(
            format!("★ [{}_]/10", state.detail_rating_val),
            Style::default().fg(theme.fg),
        ))
    } else {
        Line::from(Span::styled(
            format!("★ {} / 10", d.rating.map_or("-".into(), |r| r.to_string())),
            Style::default().fg(theme.fg),
        ))
    };
    lines.push((Constraint::Length(1), cd_rating));

    // Spacer
    lines.push(helpers::spacer());

    // Footer hints (no s:статус)
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled(
            i18n::t(state.locale, Message::DetailFooterCd),
            theme.muted_style(),
        )),
    ));

    lines
}

fn cd_subline(d: &DetailData, theme: &Theme) -> (Constraint, Line<'static>) {
    let mut parts: Vec<Span> = Vec::new();
    if let Some(ref artist) = d.cd_artist {
        parts.push(Span::styled(artist.clone(), theme.muted_style()));
        parts.push(Span::styled(" · ", theme.muted_style()));
    }
    if let Some(y) = d.year {
        parts.push(Span::styled(y.to_string(), theme.muted_style()));
        parts.push(Span::styled(" · ", theme.muted_style()));
    }
    if let Some(ref at) = d.cd_album_type {
        parts.push(Span::styled(at.clone(), theme.muted_style()));
    }
    if parts.is_empty() {
        parts.push(Span::styled("-", theme.muted_style()));
    }
    (Constraint::Length(1), Line::from(parts))
}
