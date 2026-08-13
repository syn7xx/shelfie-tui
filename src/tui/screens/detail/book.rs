use ratatui::{
    layout::Constraint,
    text::{Line, Span},
};

use crate::i18n::{self, Message};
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
        helpers::section_header(i18n::t(state.locale, Message::SectionStatus), theme),
        helpers::status_line(d, state, theme),
    ];

    // Spacer
    lines.push(helpers::spacer());

    // -- Информация --
    lines.push(helpers::section_header(
        i18n::t(state.locale, Message::SectionInfo),
        theme,
    ));

    if let Some(ref publisher) = d.book_publisher {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailPublisher, publisher),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref isbn) = d.book_isbn {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailIsbn, isbn),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(pages) = d.book_pages {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailPages, &pages.to_string()),
                theme.muted_style(),
            )),
        ));
    }
    if let Some(ref genres) = d.book_genres {
        lines.push((
            Constraint::Length(1),
            Line::from(Span::styled(
                i18n::fmt(state.locale, Message::DetailGenres, genres),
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
            i18n::t(state.locale, Message::DetailFooterStatus),
            theme.muted_style(),
        )),
    ));

    lines
}

fn book_subline(d: &DetailData, theme: &Theme) -> (Constraint, Line<'static>) {
    let mut strings: Vec<String> = Vec::new();
    if let Some(ref author) = d.book_author {
        strings.push(author.clone());
    }
    if let Some(y) = d.year {
        strings.push(y.to_string());
    }
    if let Some(ref genres) = d.book_genres {
        strings.push(genres.clone());
    }
    let text = if strings.is_empty() {
        "-".to_string()
    } else {
        strings.join(" · ")
    };
    (
        Constraint::Length(1),
        Line::from(Span::styled(text, theme.muted_style())),
    )
}
