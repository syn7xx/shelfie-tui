use crate::tui::state::UiState;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem as RListItem, Paragraph},
    Frame,
};

const EDITIONS: [&str; 3] = ["DVD", "Blu-ray", "4K UHD"];

pub fn render(f: &mut Frame, state: &UiState, area: Rect) {
    // Edition type picker
    if state.add_pending.is_some() {
        let pending = state.add_pending.as_ref().unwrap();
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Тип издания ");
        let inner = block.inner(area);
        f.render_widget(block, area);

        let chunks = Layout::default()
            .constraints([
                Constraint::Length(2),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(inner);

        f.render_widget(
            Paragraph::new(format!("Фильм: {}", pending.title))
                .style(Style::default().fg(Color::White)),
            chunks[0],
        );

        let items: Vec<RListItem> = EDITIONS
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let style = if i == state.add_selected {
                    Style::default().fg(Color::Black).bg(Color::White)
                } else {
                    Style::default().fg(Color::White)
                };
                RListItem::new(*e).style(style)
            })
            .collect();
        f.render_widget(List::new(items), chunks[1]);

        f.render_widget(
            Paragraph::new("Enter: выбрать  Esc: отмена  ↑↓: навигация")
                .style(Style::default().fg(Color::DarkGray)),
            chunks[2],
        );
        return;
    }

    // Normal search view
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Добавление (Esc: отмена) ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

    let search_display = if state.add_query.is_empty() {
        "Поиск: _".to_string()
    } else {
        let c = state.add_cursor.min(state.add_query.len());
        format!("Поиск: {}|{}", &state.add_query[..c], &state.add_query[c..])
    };
    f.render_widget(
        Paragraph::new(search_display).style(Style::default().fg(Color::White)),
        chunks[0],
    );

    if state.add_searching {
        f.render_widget(
            Paragraph::new("Поиск...").style(Style::default().fg(Color::Gray)),
            chunks[1],
        );
    } else if state.add_searched && state.add_results.is_empty() {
        f.render_widget(
            Paragraph::new("Ничего не найдено").style(Style::default().fg(Color::Gray)),
            chunks[1],
        );
    } else if !state.add_results.is_empty() {
        let items: Vec<RListItem> = state
            .add_results
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let style = if i == state.add_selected {
                    Style::default().fg(Color::Black).bg(Color::White)
                } else {
                    Style::default().fg(Color::White)
                };
                RListItem::new(format!(
                    "{} ({})",
                    r.title,
                    r.year.map_or("-".into(), |y| y.to_string())
                ))
                .style(style)
            })
            .collect();
        f.render_widget(List::new(items), chunks[1]);
    }

    let hint = if state.add_results.is_empty() {
        "Enter: искать  Esc: отмена"
    } else {
        "Enter: выбрать  Esc: отмена  ↑↓: навигация"
    };
    f.render_widget(
        Paragraph::new(hint).style(Style::default().fg(Color::DarkGray)),
        chunks[2],
    );
}
