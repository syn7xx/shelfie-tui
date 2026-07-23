use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

use crate::tui::state::{status_label, ListItem, UiState, STATUS_FILTERS, TAB_NAMES};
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
        Cell::from("Title").style(header_style),
        Cell::from("Year").style(header_style),
        Cell::from("Status").style(header_style),
        Cell::from("\u{2605}").style(header_style),
    ]);

    if items.is_empty() {
        let empty = Paragraph::new("No items. Press 'a' to add.")
            .block(Block::default().borders(Borders::ALL))
            .style(Style::default().fg(theme.tab_inactive));
        f.render_widget(empty, area);
        return;
    }

    let visible_rows = (area.height as usize).saturating_sub(3);
    let max_scroll = items.len().saturating_sub(visible_rows);
    let scroll = state.scroll.min(max_scroll);

    // Auto-scroll to keep selection visible
    let visible_start = scroll;
    let visible_end = (scroll + visible_rows).min(items.len());
    let selected = state.selected.min(items.len().saturating_sub(1));

    let visible = &items[visible_start.min(items.len())..visible_end];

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
                Cell::from(item.rating.map_or("-".into(), |r| r.to_string())).style(base),
            ])
        })
        .collect();

    let widths = [
        Constraint::Percentage(50),
        Constraint::Length(6),
        Constraint::Length(12),
        Constraint::Length(4),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(table, area);
}

fn render_status(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    let filter_label = STATUS_FILTERS
        .iter()
        .position(|&s| s == state.status_filter)
        .map_or("all", |_| &state.status_filter);

    let text = if state.search_active {
        format!("search: {}  (Enter:apply  Esc:cancel)", state.search_query)
    } else {
        format!(
            " q:quit  f:filter({})  /:search  1-4:tabs  \u{2191}\u{2193}:nav  Enter:detail  a:add  d:del",
            filter_label
        )
    };

    let p = Paragraph::new(text).style(Style::default().fg(theme.tab_inactive));
    f.render_widget(p, area);
}
