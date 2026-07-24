use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::tui::components;
use crate::tui::theme::Theme;

pub fn render(f: &mut Frame, theme: &Theme, area: Rect) {
    let inner = components::render_modal_frame(f, area, " ? Справка ", theme);

    // Split: title + sections + hint
    let content = vec![
        (
            "",
            vec![
                ("j / ↓", "вниз"),
                ("k / ↑", "вверх"),
                ("PgUp / PgDn", "страницами"),
                ("Home / End", "начало / конец"),
                ("1 – 4", "вкладки (фильмы/книги/игры/музыка)"),
            ],
        ),
        (
            "Действия",
            vec![
                ("a", "добавить"),
                ("d", "удалить (с подтверждением)"),
                ("s", "статус (план → смотрю → готово → брошено)"),
                ("r", "рейтинг 1–10"),
                ("Enter", "детальный просмотр / подтвердить"),
            ],
        ),
        (
            "Поиск и фильтр",
            vec![
                ("/", "поиск по названию"),
                ("f", "фильтр по статусу"),
                ("F", "сброс фильтров"),
            ],
        ),
        (
            "Система",
            vec![
                ("t", "сменить тему (Tokyo Night / Catppuccin / Dracula)"),
                ("q / Esc", "выход / назад"),
                ("? / h", "справка"),
            ],
        ),
    ];

    let mut constraints: Vec<Constraint> = Vec::new();
    let mut lines: Vec<Line> = Vec::new();

    for (section, keys) in &content {
        // Section header
        if !section.is_empty() {
            constraints.push(Constraint::Length(1));
            lines.push(Line::from(Span::styled(
                format!("── {} ──", section),
                Style::default()
                    .fg(theme.fg)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            )));
        }

        for (key, desc) in keys {
            constraints.push(Constraint::Length(1));
            lines.push(Line::from(vec![
                Span::styled(format!("  {:>12}  ", key), Style::default().fg(theme.fg)),
                Span::styled(*desc, theme.muted_style()),
            ]));
        }

        // Blank line between sections
        constraints.push(Constraint::Length(1));
        lines.push(Line::from(""));
    }

    // Dismiss hint
    constraints.push(Constraint::Length(1));
    lines.push(Line::from(Span::styled(
        "  Нажмите любую клавишу чтобы закрыть",
        theme.muted_style(),
    )));

    let chunks = Layout::default().constraints(constraints).split(inner);

    for (i, line) in lines.iter().enumerate() {
        if i < chunks.len() {
            f.render_widget(Paragraph::new(line.clone()), chunks[i]);
        }
    }
}
