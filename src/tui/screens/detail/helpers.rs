use ratatui::{
    layout::Constraint,
    style::Style,
    text::{Line, Span},
};

use crate::i18n;
use crate::tui::state::{DetailData, UiState};
use crate::tui::theme::Theme;

/// Simple word-wrap by width in chars.
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let word_chars = word.chars().count();
        if current.is_empty() {
            current = word.to_string();
        } else if current.chars().count() + 1 + word_chars <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current.clone());
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Bold title line.
pub fn title_line(d: &DetailData, theme: &Theme) -> (Constraint, Line<'static>) {
    (
        Constraint::Length(1),
        Line::from(Span::styled(
            d.title.clone(),
            Style::default()
                .fg(theme.fg)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )),
    )
}

/// Section header: "── Name ──".
pub fn section_header(name: &str, theme: &Theme) -> (Constraint, Line<'static>) {
    (
        Constraint::Length(1),
        Line::from(Span::styled(
            format!("── {} ──", name),
            theme.header_style(),
        )),
    )
}

/// Empty spacer line.
pub fn spacer() -> (Constraint, Line<'static>) {
    (Constraint::Length(1), Line::from(""))
}

/// Append wrapped description lines (max 4).
pub fn append_description(
    lines: &mut Vec<(Constraint, Line<'static>)>,
    d: &DetailData,
    theme: &Theme,
    inner_width: usize,
) {
    if let Some(ref desc) = d.description {
        if !desc.is_empty() && desc != "-" {
            let wrapped = wrap_text(desc, inner_width);
            for line_text in wrapped.iter() {
                lines.push((
                    Constraint::Length(1),
                    Line::from(Span::styled(line_text.clone(), theme.muted_style())),
                ));
            }
        }
    }
}

/// Status + rating line for movie/game detail.
pub fn status_line(d: &DetailData, state: &UiState, theme: &Theme) -> (Constraint, Line<'static>) {
    let sc = theme.status_color(&d.status);
    let line = if state.detail_rating_input {
        Line::from(vec![
            Span::styled(
                format!(
                    "● {}  ",
                    i18n::status_label(state.locale, d.item_type, &d.status)
                ),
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
                i18n::status_label(state.locale, d.item_type, &d.status),
                d.rating.map_or("-".into(), |r| r.to_string())
            ),
            Style::default().fg(sc),
        )])
    };
    (Constraint::Length(1), line)
}
