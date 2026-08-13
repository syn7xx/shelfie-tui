use ratatui::{
    layout::Constraint,
    style::Style,
    widgets::{Cell, Row},
};

use crate::i18n::{self, Locale, Message};
use crate::tui::state::{ItemType, ListItem};
use crate::tui::theme::Theme;

/// Build game-table rows and header. Games have status + platform column.
pub fn build_table<'a>(
    items: &[(usize, &'a ListItem)],
    selected: usize,
    theme: &Theme,
    locale: Locale,
) -> (Row<'a>, Vec<Row<'a>>, Vec<Constraint>) {
    let header = Row::new([
        Cell::from(i18n::t(locale, Message::ColTitle)),
        Cell::from(i18n::t(locale, Message::ColStatus)),
        Cell::from(i18n::t(locale, Message::ColPlatform)),
        Cell::from("★"),
    ]);

    let rows: Vec<Row> = items
        .iter()
        .map(|&(global, item)| {
            let is_selected = global == selected;
            let base = if is_selected {
                theme.row_selected_style()
            } else {
                theme.row_style(global % 2 == 0)
            };
            let label = i18n::status_label(locale, ItemType::Game, &item.status);
            let status_style = Style::default()
                .fg(theme.status_color(&item.status))
                .bg(base.bg.unwrap_or(theme.bg));

            let prefix = if is_selected { "▐ " } else { "  " };

            Row::new([
                Cell::from(format!("{}{}", prefix, item.title)),
                Cell::from(label).style(status_style),
                Cell::from(item.platform.as_deref().unwrap_or("-")),
                Cell::from(item.rating.map_or("-".into(), |r| r.to_string())),
            ])
            .style(base)
        })
        .collect();

    let widths = vec![
        Constraint::Percentage(38),
        Constraint::Length(12),
        Constraint::Length(18),
        Constraint::Length(4),
    ];

    (header, rows, widths)
}
