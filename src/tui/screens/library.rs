use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

use crate::tui::state::{
    status_label, ListItem, UiState, STATUS_FILTERS, STATUS_FILTER_LABELS, TAB_NAMES,
};
use crate::tui::theme::Theme;

pub fn render(f: &mut Frame, state: &UiState, items: &[ListItem], theme: &Theme, area: Rect) {
    let chunks = Layout::default()
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    render_tabs(f, state, theme, chunks[0]);
    render_table(f, state, items, theme, chunks[1]);
    render_status(f, state, theme, chunks[2]);
}

fn render_tabs(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    let titles: Vec<String> = TAB_NAMES.iter().map(|&t| t.to_string()).collect();
    let tabs = Tabs::new(titles)
        .select(state.active_tab)
        .style(Style::default().fg(theme.tab_inactive))
        .highlight_style(
            Style::default()
                .fg(theme.accent_for_tab(state.active_tab))
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, area);
}

fn render_table(f: &mut Frame, state: &UiState, items: &[ListItem], theme: &Theme, area: Rect) {
    let header_style = Style::default().fg(theme.fg).add_modifier(Modifier::BOLD);
    let header = Row::new([
        Cell::from("Название").style(header_style),
        Cell::from("Год").style(header_style),
        Cell::from("Статус").style(header_style),
        Cell::from("Издание").style(header_style),
        Cell::from("\u{2605}").style(header_style),
    ]);

    if items.is_empty() {
        let empty = Paragraph::new("Нет записей. 'a' — добавить")
            .block(Block::default().borders(Borders::ALL))
            .style(Style::default().fg(theme.tab_inactive));
        f.render_widget(empty, area);
        return;
    }

    let visible_rows = (area.height as usize).saturating_sub(3);
    let max_scroll = items.len().saturating_sub(visible_rows);
    let scroll = state.scroll.min(max_scroll);
    let visible_start = scroll.min(items.len());
    let visible_end = (scroll + visible_rows).min(items.len());
    let selected = state.selected.min(items.len().saturating_sub(1));
    let visible = &items[visible_start..visible_end];

    let rows: Vec<Row> = visible
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let global = visible_start + i;
            let is_selected = global == selected;
            let base = if is_selected {
                Style::default().bg(theme.selected_bg).fg(theme.fg)
            } else {
                Style::default().fg(theme.fg)
            };
            let label = status_label(&item.status);
            let status_style = base.fg(theme.status_color(&item.status));

            Row::new([
                Cell::from(item.title.as_str()).style(base),
                Cell::from(item.year.map_or("-".into(), |y| y.to_string())).style(base),
                Cell::from(label).style(status_style),
                Cell::from(item.edition.as_deref().unwrap_or("-")).style(base),
                Cell::from(item.rating.map_or("-".into(), |r| r.to_string())).style(base),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(40),
            Constraint::Length(6),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(4),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(table, area);
}

fn render_status(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    let filter_idx = STATUS_FILTERS
        .iter()
        .position(|&s| s == state.status_filter)
        .unwrap_or(0);
    let filter_label = STATUS_FILTER_LABELS[filter_idx];

    let text = if state.search_active {
        format!(
            "поиск: {}  (Enter: применить  Esc: отмена)",
            state.search_query
        )
    } else {
        format!(
            " q:выход  f:фильтр({})  /:поиск  1-4:вкладки  ↑↓:нав  Enter:детали  a:добавить  d:удалить",
            filter_label
        )
    };

    f.render_widget(
        Paragraph::new(text).style(Style::default().fg(theme.tab_inactive)),
        area,
    );
}
