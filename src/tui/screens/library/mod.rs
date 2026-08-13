mod book;
mod cd;
mod game;
mod movie;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Table},
};

use crate::config::Config;
use crate::i18n::{self, Message};
use crate::tui::components;
use crate::tui::state::{
    ClickRegion, ClickTarget, ITEM_TYPES, ListItem, STATUS_FILTERS, TAB_BOOK, TAB_CD, TAB_GAME,
    UiState,
};
use crate::tui::theme::Theme;

const TAB_EMOJI: [&str; 4] = ["🎬", "📖", "🎮", "🎵"];

pub fn render(
    f: &mut Frame,
    state: &mut UiState,
    items: &[ListItem],
    theme: &Theme,
    area: Rect,
    config: &Config,
) {
    let chunks = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    render_header(f, state, items.len(), theme, chunks[0], config);
    render_table(f, state, items, theme, chunks[1]);
    render_status_bar(f, state, theme, chunks[2]);
}

/// Display width of a string in terminal columns.
/// Supplementary-plane chars (emojis) count as 2, everything else as 1.
fn display_width(s: &str) -> u16 {
    s.chars()
        .map(|c| if (c as u32) > 0xFFFF { 2u16 } else { 1u16 })
        .sum()
}

fn render_header(
    f: &mut Frame,
    state: &mut UiState,
    item_count: usize,
    theme: &Theme,
    area: Rect,
    config: &Config,
) {
    let header_chunks = Layout::default()
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);

    let title = format!(
        "shelfie  ·  {} {}",
        item_count,
        i18n::t(state.locale, Message::LibraryCount)
    );
    f.render_widget(
        Paragraph::new(title).style(theme.header_style()),
        header_chunks[0],
    );

    // Build a single Line from styled Span's — visually identical to the original
    // Tabs widget, but with per-tab style control (enables hover highlighting).
    let tab_area = header_chunks[1];
    let mut spans: Vec<Span> = Vec::new();
    let mut cursor_x = tab_area.x;

    let visible_tabs = config.tabs.visible_indices();
    let last = visible_tabs.len().saturating_sub(1);
    for (pos, &i) in visible_tabs.iter().enumerate() {
        let label = format!(
            "{} {}",
            TAB_EMOJI[i],
            i18n::item_label(state.locale, ITEM_TYPES[i])
        );
        let label_width = display_width(&label);

        let style = if i == state.active_tab {
            theme.tab_active_style(i)
        } else if state.hovered_tab == Some(i) {
            theme.tab_hover_style(i)
        } else {
            theme.tab_inactive_style()
        };

        spans.push(Span::styled(label, style));

        // Click region covers exactly the label text
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: cursor_x,
                y: tab_area.y,
                width: label_width,
                height: 1,
            },
            target: ClickTarget::Tab(i),
        });
        cursor_x += label_width;

        if pos < last {
            spans.push(Span::styled(" │ ", theme.tab_inactive_style()));
            cursor_x += 3; // divider " │ " is 3 columns
        }
    }

    let line = Line::from(spans);
    f.render_widget(Paragraph::new(line), tab_area);
}

fn render_table(f: &mut Frame, state: &mut UiState, items: &[ListItem], theme: &Theme, area: Rect) {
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
            Paragraph::new(format!(
                "📭  {}",
                i18n::t(state.locale, Message::EmptyState)
            ))
            .style(theme.muted_style()),
            chunks[0],
        );
        f.render_widget(
            Paragraph::new(i18n::t(state.locale, Message::EmptyHint)).style(theme.muted_style()),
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
        TAB_GAME => game::build_table(&visible, selected, theme, state.locale),
        TAB_CD => cd::build_table(&visible, selected, theme, state.locale),
        TAB_BOOK => book::build_table(&visible, selected, theme, state.locale),
        _ => movie::build_table(&visible, selected, theme, state.locale),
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

    // Register list item click regions (data rows only)
    for i in 0..visible.len() {
        let global_idx = visible_start + i;
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: main_chunks[0].x + 1,
                y: main_chunks[0].y + 2 + i as u16,
                width: main_chunks[0].width.saturating_sub(2),
                height: 1,
            },
            target: ClickTarget::ListItem(global_idx),
        });
    }
}

fn render_status_bar(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    let text = if state.search_active {
        i18n::fmt(state.locale, Message::StatusBarSearch, &state.search_query)
    } else if state.active_tab == TAB_CD {
        i18n::t(state.locale, Message::StatusBarCd).to_string()
    } else {
        let filter_idx = STATUS_FILTERS
            .iter()
            .position(|&s| s == state.status_filter)
            .unwrap_or(0);
        let filter_label =
            i18n::status_filter_labels(state.locale, ITEM_TYPES[state.active_tab])[filter_idx];
        i18n::fmt(state.locale, Message::StatusBarFilter, filter_label)
    };

    f.render_widget(Paragraph::new(text).style(theme.muted_style()), area);
}
