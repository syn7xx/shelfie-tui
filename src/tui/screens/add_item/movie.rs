use crate::i18n::{self, Message};
use crate::tui::components;
use crate::tui::state::{ClickRegion, ClickTarget, TAB_GAME, UiState};
use crate::tui::theme::Theme;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders, List, ListItem as RListItem, Paragraph},
};

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title({
            let emoji = if state.active_tab == TAB_GAME {
                "🎮"
            } else {
                "🎬"
            };
            i18n::fmt(state.locale, Message::AddMovieSearchTitle, emoji)
        })
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Close region covers the whole screen; specific regions override
    state.click_regions.push(ClickRegion {
        area,
        target: ClickTarget::Close,
    });

    let chunks = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

    // Search input
    let search_display = if state.add_query.is_empty() {
        "▸ _".to_string()
    } else {
        let c = state.add_cursor.min(state.add_query.len());
        format!("▸ {}|{}", &state.add_query[..c], &state.add_query[c..])
    };
    f.render_widget(
        Paragraph::new(search_display).style(Style::default().fg(theme.fg)),
        chunks[0],
    );

    // Results / status
    if state.add_searching {
        f.render_widget(
            Paragraph::new(i18n::t(state.locale, Message::AddSearching)).style(theme.muted_style()),
            chunks[1],
        );
    } else if state.add_searched && state.add_results.is_empty() {
        f.render_widget(
            Paragraph::new(i18n::t(state.locale, Message::AddNotFound)).style(theme.muted_style()),
            chunks[1],
        );
    } else if !state.add_results.is_empty() {
        render_results(f, state, theme, chunks[1]);
    }

    // Hint
    let tab_hint = i18n::t(state.locale, Message::AddModeHint);
    let hint = if let Some(ref err) = state.add_error {
        format!("⚠ {}", err)
    } else if state.add_results.is_empty() {
        format!(
            "{}  •  {}",
            i18n::t(state.locale, Message::AddSearchHint),
            tab_hint
        )
    } else {
        format!(
            "{}  •  {}",
            i18n::t(state.locale, Message::AddSelectHint),
            tab_hint
        )
    };
    f.render_widget(
        Paragraph::new(hint).style(if state.add_error.is_some() {
            theme.error_style()
        } else {
            theme.muted_style()
        }),
        chunks[2],
    );
}

fn render_results(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect) {
    let total = state.add_results.len();
    let visible_rows = (area.height as usize).saturating_sub(1);
    let max_scroll = total.saturating_sub(visible_rows);
    let mut scroll = state.add_scroll.min(max_scroll);
    if state.add_selected < scroll {
        scroll = state.add_selected;
    } else if state.add_selected >= scroll + visible_rows {
        scroll = state
            .add_selected
            .saturating_sub(visible_rows.saturating_sub(1));
    }
    scroll = scroll.min(max_scroll);
    let end = (scroll + visible_rows).min(total);

    let items: Vec<RListItem> = state.add_results[scroll..end]
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let global = scroll + i;
            let style = if global == state.add_selected {
                Style::default().fg(theme.fg).bg(theme.selected_bg)
            } else {
                Style::default().fg(theme.fg)
            };
            let prefix = if global == state.add_selected {
                "▐ "
            } else {
                "  "
            };

            let mut line = format!(
                "{}{} ({})",
                prefix,
                r.title,
                r.year.as_deref().unwrap_or("-")
            );
            if let Some(ref ot) = r.original_title {
                line.push_str(" — ");
                line.push_str(ot);
            }
            if let Some(ref country) = r.country {
                line.push_str(", ");
                line.push_str(country);
            }
            RListItem::new(line).style(style)
        })
        .collect();

    let list_chunks = Layout::default()
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    f.render_widget(List::new(items), list_chunks[0]);
    if total > visible_rows {
        components::render_scrollbar(f, list_chunks[1], scroll, total, visible_rows, theme);
    }

    // Register click regions for search results
    for i in 0..(end - scroll) {
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: list_chunks[0].x,
                y: list_chunks[0].y + i as u16,
                width: list_chunks[0].width,
                height: 1,
            },
            target: ClickTarget::AddResult(scroll + i),
        });
    }
}

/// Generic picker — used for movie edition type and game platform selection.
pub fn render_picker(
    f: &mut Frame,
    state: &mut UiState,
    theme: &Theme,
    area: Rect,
    title: &str,
    items: &[&str],
) {
    let pending = state.add_pending.as_ref().unwrap();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(title)
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

    let mut info = format!(
        "{} ({})",
        pending.title,
        pending.year.as_deref().unwrap_or("-")
    );
    if let Some(ref ot) = pending.original_title {
        info.push_str(" — ");
        info.push_str(ot);
    }
    f.render_widget(Paragraph::new(info).style(theme.header_style()), chunks[0]);

    let list_items: Vec<RListItem> = items
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let style = if i == state.add_selected {
                Style::default().fg(theme.fg).bg(theme.selected_bg)
            } else {
                Style::default().fg(theme.fg)
            };
            let label = if i == state.add_selected {
                format!("▐ {}", e)
            } else {
                format!("  {}", e)
            };
            RListItem::new(label).style(style)
        })
        .collect();

    f.render_widget(List::new(list_items), chunks[1]);

    // Register click regions for picker options
    for i in 0..items.len() {
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: chunks[1].x,
                y: chunks[1].y + i as u16,
                width: chunks[1].width,
                height: 1,
            },
            target: ClickTarget::PickerOption(i),
        });
    }

    // Close region for the entire modal
    state.click_regions.push(ClickRegion {
        area,
        target: ClickTarget::Close,
    });

    let hint = if let Some(ref err) = state.add_error {
        format!("⚠ {}", err)
    } else {
        i18n::t(state.locale, Message::AddSelectHint).to_string()
    };
    f.render_widget(
        Paragraph::new(hint).style(if state.add_error.is_some() {
            theme.error_style()
        } else {
            theme.muted_style()
        }),
        chunks[2],
    );
}
