use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem as RListItem, Paragraph},
};
use ratatui_image::{FilterType, Resize, StatefulImage, protocol::StatefulProtocol};

use crate::i18n::{self, Message};
use crate::tui::file_picker::EntryKind;
use crate::tui::state::{ClickRegion, ClickTarget, UiState};
use crate::tui::theme::Theme;

/// Render the cover file browser as a modal layer above the item form.
pub fn render(
    f: &mut Frame,
    state: &mut UiState,
    theme: &Theme,
    area: Rect,
    protocol: &mut Option<StatefulProtocol>,
) {
    let locale = state.locale;
    let overlay = centered(area, 84, 80);

    f.render_widget(Clear, overlay);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(i18n::t(locale, Message::PickerTitle))
        .title_style(theme.header_style());
    let inner = block.inner(overlay);
    f.render_widget(block, overlay);

    // Close region covers the whole overlay; row regions are added after, so
    // they take priority when clicked.
    state.click_regions.push(ClickRegion {
        area: overlay,
        target: ClickTarget::Close,
    });

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(inner);
    let cols = Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(chunks[1]);

    let mut regions: Vec<ClickRegion> = Vec::new();
    {
        let Some(picker) = state.file_picker.as_ref() else {
            return;
        };

        f.render_widget(
            Paragraph::new(picker.dir.to_string_lossy().to_string()).style(theme.muted_style()),
            chunks[0],
        );

        let rows = cols[0].height as usize;
        let mut items: Vec<RListItem> = Vec::new();
        for (idx, entry) in picker
            .entries
            .iter()
            .enumerate()
            .skip(picker.scroll)
            .take(rows)
        {
            let selected = idx == picker.selected;
            let marker = if selected { "▐ " } else { "  " };
            let suffix = if entry.kind == EntryKind::Dir {
                "/"
            } else {
                ""
            };
            let style = if selected {
                Style::default().fg(theme.fg).bg(theme.selected_bg)
            } else {
                Style::default().fg(theme.fg)
            };
            items.push(RListItem::new(Line::from(Span::styled(
                format!("{marker}{}{suffix}", entry.name),
                style,
            ))));
            regions.push(ClickRegion {
                area: Rect {
                    x: cols[0].x,
                    y: cols[0].y + (idx - picker.scroll) as u16,
                    width: cols[0].width,
                    height: 1,
                },
                target: ClickTarget::FilePickerRow(idx),
            });
        }
        f.render_widget(List::new(items), cols[0]);

        if picker.entries.is_empty() {
            let msg = match &picker.error {
                Some(e) => i18n::fmt(locale, Message::PickerErrRead, e),
                None => i18n::t(locale, Message::PickerEmpty).to_string(),
            };
            f.render_widget(
                Paragraph::new(msg).style(theme.error_style()).centered(),
                cols[0],
            );
        }

        let selected_name = picker
            .selected_file()
            .map(|p| p.to_string_lossy().to_string());
        render_preview(f, &cols[1], protocol, locale, selected_name.as_deref());
    }
    state.click_regions.extend(regions);

    f.render_widget(
        Paragraph::new(i18n::t(locale, Message::PickerHint)).style(theme.muted_style()),
        chunks[2],
    );
}

fn render_preview(
    f: &mut Frame,
    area: &Rect,
    protocol: &mut Option<StatefulProtocol>,
    locale: crate::i18n::Locale,
    selected: Option<&str>,
) {
    let title = selected.unwrap_or("");
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(title);
    let inner = block.inner(*area);
    f.render_widget(block, *area);

    match protocol {
        Some(protocol) => {
            let resize = Resize::Scale(Some(FilterType::Triangle));
            let image = StatefulImage::default().resize(resize);
            f.render_stateful_widget(image, inner, protocol);
        }
        None => {
            let msg = if selected.is_some() {
                Message::PickerPreviewHint
            } else {
                Message::PickerNoPreview
            };
            f.render_widget(
                Paragraph::new(i18n::t(locale, msg))
                    .style(Style::default().fg(Color::Gray))
                    .centered(),
                inner,
            );
        }
    }
}

/// A rectangle centered in `area`, sized as a percentage of it.
fn centered(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let vertical = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(area);
    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(vertical[1])[1]
}
