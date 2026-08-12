use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::tui::state::{ClickRegion, ClickTarget};
use crate::tui::theme::Theme;

pub fn render(f: &mut Frame, state: &mut crate::tui::state::UiState, theme: &Theme, area: Rect) {
    let content: Vec<(&str, &[(&str, &str)])> = vec![
        (
            "Навигация",
            &[
                ("↓ / ↑", "вниз / вверх"),
                ("PgUp / PgDn", "страницами"),
                ("Home / End", "начало / конец"),
                ("← / →", "вкладки: фильмы, книги, игры, музыка"),
            ],
        ),
        (
            "Действия",
            &[
                ("a", "добавить"),
                ("d", "удалить"),
                ("s", "статус: план → в процессе → готово → брошено"),
                ("r", "рейтинг 1–10"),
                ("Enter", "детальный просмотр / подтвердить"),
            ],
        ),
        (
            "Поиск и фильтр",
            &[
                ("/", "поиск по названию"),
                ("f", "фильтр по статусу"),
                ("F", "сброс фильтров"),
            ],
        ),
        (
            "Система",
            &[
                ("t", "тема: Tokyo Night / Catppuccin / Dracula"),
                ("q / Esc", "выход / назад"),
            ],
        ),
    ];

    // Build lines and count total height
    let mut lines: Vec<Line> = Vec::new();
    for (section, keys) in &content {
        lines.push(Line::from(Span::styled(
            format!(" {} ", section),
            Style::default()
                .fg(theme.fg)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )));
        for (key, desc) in *keys {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:<20}", key),
                    Style::default().fg(theme.accent_for_tab(0)),
                ),
                Span::styled(*desc, theme.muted_style()),
            ]));
        }
        lines.push(Line::from(""));
    }
    // Footer
    lines.push(Line::from(Span::styled(
        "  Esc — закрыть",
        theme.muted_style(),
    )));

    // Calculate modal size: need 2 (border) + lines
    let h = (lines.len() as u16 + 2).min(area.height);
    let w = 60u16.min(area.width);
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(h)) / 2;
    let modal_area = Rect::new(area.x + x, area.y + y, w, h);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(" ? Справка ")
        .title_style(theme.header_style());
    f.render_widget(&block, modal_area);
    let inner = block.inner(modal_area);

    // Close region covering the whole help modal
    state.click_regions.push(ClickRegion {
        area: modal_area,
        target: ClickTarget::Close,
    });

    let constraints: Vec<Constraint> = lines.iter().map(|_| Constraint::Length(1)).collect();
    let chunks = Layout::default().constraints(constraints).split(inner);

    for (i, line) in lines.iter().enumerate() {
        if i < chunks.len() {
            f.render_widget(Paragraph::new(line.clone()), chunks[i]);
        }
    }
}
