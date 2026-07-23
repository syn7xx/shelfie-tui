use ratatui::{
    layout::Constraint,
    style::Style,
    text::{Line, Span},
};

use crate::tui::state::{status_label, DetailData, UiState};
use crate::tui::theme::Theme;

use super::helpers::wrap_text;

/// Build content lines for movie/book/game detail view.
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
    // Year · Country · Genres
    lines.push((Constraint::Length(1), subline(d, theme)));

    // Spacer
    lines.push((Constraint::Length(1), Line::from("")));

    // -- Статус --
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled("── Статус ──", theme.header_style())),
    ));
    lines.push((Constraint::Length(1), status_line(d, state, theme)));
    if let Some(ref ed) = d.edition {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(ed.clone(), theme.muted_style())),
        ));
    }

    // Spacer
    lines.push((Constraint::Length(1), Line::from("")));

    // -- Информация --
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled("── Информация ──", theme.header_style())),
    ));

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

    // ⏱ runtime + 🎬 director
    lines.push((
        Constraint::Length(1),
        Line::from(vec![
            Span::styled(
                format!(
                    "⏱ {}",
                    d.runtime.map_or("-".into(), |r| format!("{} мин", r))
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
    lines.push((Constraint::Length(1), Line::from("")));

    // Footer hints
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled(
            "s:статус  r:рейтинг  d:удалить  Esc:назад",
            theme.muted_style(),
        )),
    ));

    lines
}

fn subline(d: &DetailData, theme: &Theme) -> Line<'static> {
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
    Line::from(parts)
}

fn status_line(d: &DetailData, state: &UiState, theme: &Theme) -> Line<'static> {
    let sc = theme.status_color(&d.status);
    if state.detail_rating_input {
        Line::from(vec![
            Span::styled(
                format!("● {}  ", status_label(&d.status)),
                Style::default().fg(sc),
            ),
            Span::styled(
                format!("★ [{}_]/10", state.detail_rating_val),
                Style::default().fg(sc),
            ),
        ])
    } else {
        Line::from(vec![Span::styled(
            format!(
                "● {}                    ★ {} / 10",
                status_label(&d.status),
                d.rating.map_or("-".into(), |r| r.to_string())
            ),
            Style::default().fg(sc),
        )])
    }
}
