use crate::tui::state::{status_label, DetailData, UiState};
use crate::tui::theme::Theme;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render(
    f: &mut Frame,
    state: &UiState,
    data: Option<&DetailData>,
    theme: &Theme,
    area: Rect,
) {
    let title = if state.detail_delete_confirm {
        " Удалить? (y/n) "
    } else {
        " Детали "
    };
    let block = Block::default().borders(Borders::ALL).title(title);
    let inner = block.inner(area);
    f.render_widget(block, area);

    if let Some(d) = data {
        let n = if state.detail_rating_input { 11 } else { 10 };
        let chunks = Layout::default()
            .constraints(vec![Constraint::Length(1); n])
            .split(inner);

        let mut lines: Vec<(String, Color)> = vec![
            (format!("Название: {}", d.title), Color::White),
            (
                format!("Год: {}", d.year.map_or("-".into(), |y| y.to_string())),
                Color::Gray,
            ),
            (
                format!("Статус: {}", status_label(&d.status)),
                theme.status_color(&d.status),
            ),
            (
                format!(
                    "Рейтинг: {}",
                    d.rating.map_or("-".into(), |r| r.to_string())
                ),
                Color::Yellow,
            ),
        ];

        if let Some(ref desc) = d.description {
            let short = if desc.len() > 80 {
                format!("{}...", &desc[..80])
            } else {
                desc.clone()
            };
            lines.push((format!("Описание: {}", short), Color::Gray));
        } else {
            lines.push(("Описание: -".into(), Color::DarkGray));
        }

        lines.push((
            format!(
                "Хронометраж: {}",
                d.runtime.map_or("-".into(), |r| format!("{} мин", r))
            ),
            Color::Gray,
        ));
        lines.push((
            format!(
                "Страна: {}",
                if d.countries.is_empty() {
                    "-"
                } else {
                    &d.countries
                }
            ),
            Color::Gray,
        ));
        lines.push((
            format!(
                "Жанры: {}",
                if d.genres.is_empty() { "-" } else { &d.genres }
            ),
            Color::Gray,
        ));
        lines.push((
            format!("Режиссёр: {}", d.director.as_deref().unwrap_or("-")),
            Color::Gray,
        ));
        lines.push((
            format!("Издание: {}", d.edition.as_deref().unwrap_or("-")),
            Color::Gray,
        ));

        if state.detail_rating_input {
            lines.push(("".into(), Color::White));
            lines.push((
                format!("Рейтинг (1-10): {}_", state.detail_rating_val),
                Color::Yellow,
            ));
        }

        lines.push((
            String::from("s:статус  r:рейтинг  d:удалить  Esc:назад"),
            Color::DarkGray,
        ));

        for (i, (text, color)) in lines.iter().enumerate() {
            if i < chunks.len() {
                f.render_widget(
                    Paragraph::new(text.as_str()).style(Style::default().fg(*color)),
                    chunks[i],
                );
            }
        }
    } else {
        f.render_widget(
            Paragraph::new("Загрузка...").style(Style::default().fg(Color::Gray)),
            inner,
        );
    }
}
