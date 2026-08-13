use ratatui::{
    layout::Constraint,
    widgets::{Cell, Row},
};

use crate::i18n::{self, Locale, Message};
use crate::tui::state::ListItem;
use crate::tui::theme::Theme;

/// Build CD-table rows and header. Music tab has artist + album_type columns, no status.
pub fn build_table<'a>(
    items: &[(usize, &'a ListItem)],
    selected: usize,
    theme: &Theme,
    locale: Locale,
) -> (Row<'a>, Vec<Row<'a>>, Vec<Constraint>) {
    let header = Row::new([
        Cell::from(i18n::t(locale, Message::ColTitle)),
        Cell::from(i18n::t(locale, Message::ColYear)),
        Cell::from(i18n::t(locale, Message::ColArtist)),
        Cell::from(i18n::t(locale, Message::ColType)),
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

            let prefix = if is_selected { "▐ " } else { "  " };

            Row::new([
                Cell::from(format!("{}{}", prefix, item.title)),
                Cell::from(item.year.map_or("-".into(), |y| y.to_string())),
                Cell::from(item.artist.as_deref().unwrap_or("-")),
                Cell::from(item.album_type.as_deref().unwrap_or("-")),
                Cell::from(item.rating.map_or("-".into(), |r| r.to_string())),
            ])
            .style(base)
        })
        .collect();

    let widths = vec![
        Constraint::Percentage(40),
        Constraint::Length(6),
        Constraint::Length(14),
        Constraint::Length(10),
        Constraint::Length(4),
    ];

    (header, rows, widths)
}
