use ratatui::{
    layout::Constraint,
    style::Style,
    text::{Line, Span},
};

use crate::tui::state::{DetailData, UiState};
use crate::tui::theme::Theme;

use super::helpers::wrap_text;

/// Build content lines for CD/music detail view.
pub fn build_content(
    d: &DetailData,
    state: &UiState,
    theme: &Theme,
    inner_width: usize,
) -> Vec<(Constraint, Line<'static>)> {
    let mut lines: Vec<(Constraint, Line)> = Vec::new();

    // Title
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled(
            d.title.clone(),
            Style::default()
                .fg(theme.fg)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )),
    ));
    // Artist · Year · Album Type
    lines.push((Constraint::Length(1), cd_subline(d, theme)));

    // Spacer
    lines.push((Constraint::Length(1), Line::from("")));

    // -- Информация --
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled("── Информация ──", theme.header_style())),
    ));
    if let Some(ref label) = d.cd_label {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("Лейбл: {}", label),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref fmt) = d.cd_format {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("Формат: {}", fmt),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref r#gen) = d.cd_genres {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("Жанры: {}", r#gen),
                theme.muted_style(),
            )),
        ));
    }

    // Description
    if let Some(ref desc) = d.description {
        if !desc.is_empty() && desc != "-" {
            let wrapped = wrap_text(desc, inner_width.saturating_sub(2));
            for line_text in wrapped.iter().take(4) {
                lines.push((
                    Constraint::Length(1),
                    Line::from(Span::styled(line_text.clone(), theme.muted_style())),
                ));
            }
        }
    }

    // Spacer
    lines.push((Constraint::Length(1), Line::from("")));

    // Rating (no status dot)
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
    lines.push((Constraint::Length(1), Line::from("")));

    // Footer hints (no s:статус)
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled(
            "r:рейтинг  d:удалить  Esc:назад",
            theme.muted_style(),
        )),
    ));

    lines
}

fn cd_subline(d: &DetailData, theme: &Theme) -> Line<'static> {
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
    Line::from(parts)
}
