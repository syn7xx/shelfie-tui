mod book;
mod cd;
mod game;
mod movie;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Modifier,
    widgets::{Block, BorderType, Borders, Paragraph, Table, Tabs},
};

use crate::tui::components;
use crate::tui::state::{
    ITEM_TYPES, ListItem, STATUS_FILTERS, TAB_CD, TAB_GAME, TAB_NAMES, UiState,
    status_filter_labels,
};
use crate::tui::theme::Theme;

const TAB_BOOK: usize = 1;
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

    // Borders(2) + header(1) + scrollbar(1) = 4 rows of overhead
    let visible_rows = (area.height as usize).saturating_sub(4);
    let max_scroll = items.len().saturating_sub(visible_rows);
    let scroll = state.scroll.min(max_scroll);
    let visible_start = scroll;
    let visible_end = (scroll + visible_rows).min(items.len());
    let selected = state.selected.min(items.len().saturating_sub(1));

    // Build (global_idx, item) pairs for zebra-stripe + selection
    let visible: Vec<(usize, &ListItem)> = items[visible_start..visible_end]
        .iter()
        .enumerate()
        .map(|(i, item)| (visible_start + i, item))
        .collect();

    // Dispatch to type-specific table builder
    let (header, rows, widths) = match state.active_tab {
        TAB_GAME => game::build_table(&visible, selected, theme),
        TAB_CD => cd::build_table(&visible, selected, theme),
        TAB_BOOK => book::build_table(&visible, selected, theme),
        _ => movie::build_table(&visible, selected, theme),
    };

    let header = header.style(theme.surface_style().add_modifier(Modifier::BOLD));

    let main_chunks = Layout::default()
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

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
        let filter_label = status_filter_labels(ITEM_TYPES[state.active_tab])[filter_idx];

        if state.active_tab == TAB_CD {
            " q:выход  /:поиск  a:добавить  ?:справка   ║   ←/→:вкладки  ↑↓:нав  Enter:детали"
                .to_string()
        } else {
            format!(
                " q:выход  f:фильтр({})  /:поиск  a:добавить  ?:справка   ║   ←/→:вкладки  ↑↓:нав  Enter:детали",
                filter_label
            )
        }
    };

    f.render_widget(Paragraph::new(text).style(theme.muted_style()), area);
}
