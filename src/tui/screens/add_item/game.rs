use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders, List, ListItem as RListItem, Paragraph},
};

use crate::tui::state::{PLATFORMS, UiState};
use crate::tui::theme::Theme;

pub fn render(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(" 🎮 Добавление игры (Esc: отмена) ")
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .constraints([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

    // Title field
    let title_style = if state.add_game_field == 0 {
        Style::default().fg(theme.fg).bg(theme.selected_bg)
    } else {
        Style::default().fg(theme.fg)
    };
    let title_display = if state.add_game_title.is_empty() {
        "▸ _".to_string()
    } else {
        format!("▸ {}", state.add_game_title)
    };
    let cursor = if state.add_game_field == 0 { "|" } else { "" };
    f.render_widget(
        Paragraph::new(format!("{} {}", title_display, cursor)).style(title_style),
        chunks[0],
    );

    // Platform label
    f.render_widget(
        Paragraph::new("  Платформа:").style(if state.add_game_field == 1 {
            Style::default().fg(theme.fg).bg(theme.selected_bg)
        } else {
            Style::default().fg(theme.fg)
        }),
        chunks[1],
    );

    // Platform list
    let visible_platforms = (chunks[2].height as usize).saturating_sub(1);
    let start = if state.add_game_platform_idx >= visible_platforms {
        state.add_game_platform_idx - visible_platforms + 1
    } else {
        0
    };
    let end = (start + visible_platforms).min(PLATFORMS.len());

    let platform_items: Vec<RListItem> = PLATFORMS[start..end]
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let global = start + i;
            let is_sel = global == state.add_game_platform_idx;
            let style = if is_sel {
                Style::default().fg(theme.fg).bg(theme.selected_bg)
            } else {
                Style::default().fg(theme.fg)
            };
            let label = if is_sel {
                format!("    ▐ {}", p)
            } else {
                format!("      {}", p)
            };
            RListItem::new(label).style(style)
        })
        .collect();
    f.render_widget(List::new(platform_items), chunks[2]);

    // Hint
    let hint = if let Some(ref err) = state.add_error {
        format!("⚠ {}", err)
    } else {
        "Tab: поле  Enter: сохранить  Esc: отмена".to_string()
    };
    f.render_widget(
        Paragraph::new(hint).style(if state.add_error.is_some() {
            theme.error_style()
        } else {
            theme.muted_style()
        }),
        chunks[3],
    );
}
