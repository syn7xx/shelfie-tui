use crate::tui::components;
use crate::tui::state::{status_label, DetailData, UiState};
use crate::tui::theme::Theme;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

pub fn render(
    f: &mut Frame,
    state: &UiState,
    data: Option<&DetailData>,
    theme: &Theme,
    area: Rect,
) {
    // Delete confirmation modal
    if state.detail_delete_confirm {
        if let Some(d) = data {
            let inner = components::render_modal_frame(f, area, " ⚠ Удаление ", theme);
            let chunks = Layout::default()
                .constraints([Constraint::Length(2), Constraint::Length(1)])
                .split(inner);

            let msg = format!("Удалить \"{}\"?", d.title);
            f.render_widget(
                Paragraph::new(msg).style(theme.header_style()).centered(),
                chunks[0],
            );
            f.render_widget(
                Paragraph::new("  [ y ] да     [ n ] нет  ")
                    .style(theme.muted_style())
                    .centered(),
                chunks[1],
            );
        }
        return;
    }

    // Normal detail view
    let title_emoji = data.map_or("🎬", |d| if d.item_type == "cd" { "💿" } else { "🎬" });
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(format!(" {} Детали ", title_emoji))
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(d) = data {
        let mut lines: Vec<(Constraint, Line)> = Vec::new();

        // Title + subline
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                d.title.clone(),
                Style::default()
                    .fg(theme.fg)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )),
        ));
        lines.push((
            Constraint::Length(1),
            if d.item_type == "cd" {
                cd_subline(d, theme)
            } else {
                subline(d, theme)
            },
        ));

        // Spacer
        lines.push((Constraint::Length(1), Line::from("")));

        if d.item_type == "cd" {
            // -- Информация section --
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
            if let Some(ref gen) = d.cd_genres {
                lines.push((
                    Constraint::Length(1),
                    Line::from(Span::styled(format!("Жанры: {}", gen), theme.muted_style())),
                ));
            }
            // Description
            let inner_width = inner.width as usize;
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
            // Rating (no status dot for CDs)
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
            // Footer hints (no s:статус for CDs)
            lines.push((
                Constraint::Length(1),
                Line::from(Span::styled(
                    "r:рейтинг  d:удалить  Esc:назад",
                    theme.muted_style(),
                )),
            ));
        } else {
            // -- Статус section --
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

            // -- Информация section --
            lines.push((
                Constraint::Length(1),
                Line::from(Span::styled("── Информация ──", theme.header_style())),
            ));

            // Description (up to 4 lines)
            let inner_width = inner.width as usize;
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
        }

        let constraints: Vec<Constraint> = lines.iter().map(|(c, _)| *c).collect();
        let chunks = Layout::default().constraints(constraints).split(inner);

        for (i, (_, line)) in lines.iter().enumerate() {
            if i < chunks.len() {
                f.render_widget(Paragraph::new(line.clone()), chunks[i]);
            }
        }
    } else {
        f.render_widget(
            Paragraph::new("Загрузка...").style(theme.muted_style()),
            inner,
        );
    }
}

fn subline<'a>(d: &'a DetailData, theme: &'a Theme) -> Line<'a> {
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

fn cd_subline<'a>(d: &'a DetailData, theme: &'a Theme) -> Line<'a> {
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

fn status_line<'a>(d: &'a DetailData, state: &'a UiState, theme: &'a Theme) -> Line<'a> {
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

/// Simple word-wrap by width in chars.
fn wrap_text(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.is_empty() {
            current = word.to_string();
        } else if current.len() + 1 + word.len() <= width {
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
