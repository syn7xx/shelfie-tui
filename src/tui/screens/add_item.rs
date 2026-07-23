use crate::tui::state::UiState;
use crate::tui::theme::Theme;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders, List, ListItem as RListItem, Paragraph},
    Frame,
};

const EDITIONS: [&str; 3] = ["DVD", "Blu-ray", "4K UHD"];

pub fn render(f: &mut Frame, state: &UiState, theme: &Theme, area: Rect) {
    // Edition type picker
    if state.add_pending.is_some() {
        let pending = state.add_pending.as_ref().unwrap();
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(theme.border_style())
            .title(" 💿 Тип издания ")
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

        f.render_widget(
            Paragraph::new(format!(
                "Фильм: {} ({})",
                pending.title,
                pending.year.map_or("-".into(), |y| y.to_string())
            ))
            .style(theme.header_style()),
            chunks[0],
        );

        let items: Vec<RListItem> = EDITIONS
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
        f.render_widget(List::new(items), chunks[1]);

        let hint_text = if let Some(ref err) = state.add_error {
            format!("⚠ {}", err)
        } else {
            "Enter: выбрать  Esc: отмена  ↑↓: навигация".to_string()
        };
        f.render_widget(
            Paragraph::new(hint_text).style(if state.add_error.is_some() {
                theme.error_style()
            } else {
                theme.muted_style()
            }),
            chunks[2],
        );
        return;
    }

    // Normal search view
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(" 🔍 Добавление (Esc: отмена) ")
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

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

    if state.add_searching {
        f.render_widget(
            Paragraph::new("  ⏳  Поиск...").style(theme.muted_style()),
            chunks[1],
        );
    } else if state.add_searched && state.add_results.is_empty() {
        f.render_widget(
            Paragraph::new("  ❌ Ничего не найдено").style(theme.muted_style()),
            chunks[1],
        );
    } else if !state.add_results.is_empty() {
        let items: Vec<RListItem> = state
            .add_results
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let style = if i == state.add_selected {
                    Style::default().fg(theme.fg).bg(theme.selected_bg)
                } else {
                    Style::default().fg(theme.fg)
                };
                let prefix = if i == state.add_selected {
                    "▐ "
                } else {
                    "  "
                };
                RListItem::new(format!(
                    "{}{} ({})",
                    prefix,
                    r.title,
                    r.year.map_or("-".into(), |y| y.to_string())
                ))
                .style(style)
            })
            .collect();
        f.render_widget(List::new(items), chunks[1]);
    }

    let hint = if let Some(ref err) = state.add_error {
        format!("⚠ {}", err)
    } else if state.add_results.is_empty() {
        "Enter: искать  Esc: отмена".to_string()
    } else {
        "Enter: выбрать  Esc: отмена  ↑↓: навигация".to_string()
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
