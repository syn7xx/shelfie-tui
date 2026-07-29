use ratatui::{
    layout::Constraint,
    text::{Line, Span},
};

use crate::tui::state::{DetailData, UiState};
use crate::tui::theme::Theme;

use super::helpers;

/// Build content lines for book detail view.
pub fn build_content(
    d: &DetailData,
    state: &UiState,
    theme: &Theme,
    inner_width: usize,
) -> Vec<(Constraint, Line<'static>)> {
    let mut lines: Vec<(Constraint, Line)> = vec![
        // Title
        helpers::title_line(d, theme),
        // Author · Year · Genres
        book_subline(d, theme),
        // Spacer
        helpers::spacer(),
        // -- Статус --
        helpers::section_header("Статус", theme),
        helpers::status_line(d, state, theme),
    ];

    // Spacer
    lines.push(helpers::spacer());

    // -- Информация --
    lines.push(helpers::section_header("Информация", theme));

    if let Some(ref publisher) = d.book_publisher {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("Издательство: {}", publisher),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref isbn) = d.book_isbn {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(format!("ISBN: {}", isbn), theme.muted_style())),
        ));
    }
    if let Some(pages) = d.book_pages {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("Страниц: {}", pages),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref genres) = d.book_genres {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                format!("Жанры: {}", genres),
                theme.muted_style(),
            )),
        ));
    }

    helpers::append_description(&mut lines, d, theme, inner_width);

    // Spacer
    lines.push(helpers::spacer());

    // Footer hints (with s:статус since books support status)
    lines.push((
        Constraint::Length(1),
        Line::from(Span::styled(
            "s:статус  r:рейтинг  d:удалить  Esc:назад",
            theme.muted_style(),
        )),
    ));

    lines
}

fn book_subline(d: &DetailData, theme: &Theme) -> (Constraint, Line<'static>) {
    let mut parts: Vec<Span> = Vec::new();
    if let Some(ref author) = d.book_author {
        parts.push(Span::styled(author.clone(), theme.muted_style()));
        parts.push(Span::styled(" · ", theme.muted_style()));
    }
    if let Some(y) = d.year {
        parts.push(Span::styled(y.to_string(), theme.muted_style()));
        parts.push(Span::styled(" · ", theme.muted_style()));
    }
    if let Some(ref genres) = d.book_genres {
        parts.push(Span::styled(genres.clone(), theme.muted_style()));
    }
    if parts.is_empty() {
        parts.push(Span::styled("-", theme.muted_style()));
    }
    (Constraint::Length(1), Line::from(parts))
}
