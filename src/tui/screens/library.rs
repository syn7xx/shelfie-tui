use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table, Tabs},
    Frame,
};

use crate::tui::components;
use crate::tui::state::{
    status_label, ListItem, UiState, STATUS_FILTERS, STATUS_FILTER_LABELS, TAB_NAMES,
};
use crate::tui::theme::Theme;

const TAB_EMOJI: [&str; 4] = ["🎬", "📖", "🎮", "🎵"];

pub fn render(f: &mut Frame, state: &UiState, items: &[ListItem], theme: &Theme, area: Rect) {
    let chunks = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    render_header(f, state, items.len(), theme, chunks[0]);
    render_table(f, state, items, theme, chunks[1]);
    render_status_bar(f, state, theme, chunks[2]);
}

fn render_header(f: &mut Frame, state: &UiState, item_count: usize, theme: &Theme, area: Rect) {
    let header_chunks = Layout::default()
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);

    let title = format!("shelfie  ·  {} записей", item_count);
    f.render_widget(
        Paragraph::new(title).style(theme.header_style()),
        header_chunks[0],
    );

    let tab_labels: Vec<String> = TAB_EMOJI
        .iter()
        .zip(TAB_NAMES.iter())
        .map(|(e, n)| format!("{} {}", e, n))
        .collect();

    let tabs = Tabs::new(tab_labels)
        .select(state.active_tab)
        .style(theme.tab_inactive_style())
        .highlight_style(theme.tab_active_style(state.active_tab))
        .divider("│");

    f.render_widget(tabs, header_chunks[1]);
}

fn render_table(f: &mut Frame, state: &UiState, items: &[ListItem], theme: &Theme, area: Rect) {
    if items.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme.border_style());
        let inner = block.inner(area);
        f.render_widget(block, area);

        let chunks = Layout::default()
            .constraints([Constraint::Length(1), Constraint::Length(1)])
            .split(inner);
        f.render_widget(
            Paragraph::new("📭  Нет записей").style(theme.muted_style()),
            chunks[0],
        );
        f.render_widget(
            Paragraph::new("Нажмите 'a' чтобы добавить").style(theme.muted_style()),
            chunks[1],
        );
        return;
    }

    let is_cd = state.active_tab == 3;

    let header = if is_cd {
        Row::new([
            Cell::from("Название"),
            Cell::from("Год"),
            Cell::from("Артист"),
            Cell::from("Тип"),
            Cell::from("★"),
        ])
    } else {
        Row::new([
            Cell::from("Название"),
            Cell::from("Год"),
            Cell::from("Статус"),
            Cell::from("Издание"),
            Cell::from("★"),
        ])
    };
    let header = header.style(theme.surface_style().add_modifier(Modifier::BOLD));

    let visible_rows = (area.height as usize).saturating_sub(3);
    let max_scroll = items.len().saturating_sub(visible_rows);
    let scroll = state.scroll.min(max_scroll);
    let visible_start = scroll;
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
                theme.row_selected_style()
            } else {
                theme.row_style(global % 2 == 0)
            };
            let label = status_label(&item.status);
            let status_style = Style::default()
                .fg(theme.status_color(&item.status))
                .bg(base.bg.unwrap_or(theme.bg));

            let prefix = if is_selected { "▐ " } else { "  " };

            if is_cd {
                Row::new([
                    Cell::from(format!("{}{}", prefix, item.title)).style(base),
                    Cell::from(item.year.map_or("-".into(), |y| y.to_string())).style(base),
                    Cell::from(item.artist.as_deref().unwrap_or("-")).style(base),
                    Cell::from(item.album_type.as_deref().unwrap_or("-")).style(base),
                    Cell::from(item.rating.map_or("-".into(), |r| r.to_string())).style(base),
                ])
            } else {
                Row::new([
                    Cell::from(format!("{}{}", prefix, item.title)).style(base),
                    Cell::from(item.year.map_or("-".into(), |y| y.to_string())).style(base),
                    Cell::from(label).style(status_style),
                    Cell::from(item.edition.as_deref().unwrap_or("-")).style(base),
                    Cell::from(item.rating.map_or("-".into(), |r| r.to_string())).style(base),
                ])
            }
        })
        .collect();

    let main_chunks = Layout::default()
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let widths = if is_cd {
        [
            Constraint::Percentage(40),
            Constraint::Length(6),
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Length(4),
        ]
    } else {
        [
            Constraint::Percentage(40),
            Constraint::Length(6),
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Length(4),
        ]
    };

    let table = Table::new(rows, widths).header(header).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme.border_style()),
    );

    f.render_widget(table, main_chunks[0]);
    components::render_scrollbar(f, main_chunks[1], scroll, items.len(), visible_rows, theme);
}

fn render_status_bar(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    let text = if state.search_active {
        format!(
            " поиск: {}  (Enter: применить  Esc: отмена)",
            state.search_query
        )
    } else {
        let filter_idx = STATUS_FILTERS
            .iter()
            .position(|&s| s == state.status_filter)
            .unwrap_or(0);
        let filter_label = STATUS_FILTER_LABELS[filter_idx];

        if state.active_tab == 3 {
            // CDs don't have status
            format!(" q:выход  /:поиск  a:добавить   ║   1-4:вкладки  j/k:нав  Enter:детали")
        } else {
            format!(
                " q:выход  f:фильтр({})  /:поиск  a:добавить   ║   1-4:вкладки  j/k:нав  Enter:детали",
                filter_label
            )
        }
    };

    f.render_widget(Paragraph::new(text).style(theme.muted_style()), area);
}
