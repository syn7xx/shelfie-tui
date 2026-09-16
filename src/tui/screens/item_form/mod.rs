use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem as RListItem, Paragraph},
};

use crate::i18n::{self, Message};
use crate::tui::state::{ClickRegion, ClickTarget, FieldKind, UiState};
use crate::tui::theme::Theme;

/// Render the manual-entry (offline) form.
pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect) {
    let Some(is_edit) = state
        .manual_form
        .as_ref()
        .map(|f| f.context.item_id().is_some())
    else {
        return;
    };
    let has_cover = state
        .manual_form
        .as_ref()
        .map(|f| f.context.has_cover())
        .unwrap_or(false);
    let locale = state.locale;

    let title = if is_edit {
        Message::EditItemTitle
    } else {
        Message::AddManualTitle
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(i18n::t(locale, title))
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Close region covers the whole screen; field regions override it.
    state.click_regions.push(ClickRegion {
        area,
        target: ClickTarget::Close,
    });

    let chunks = Layout::default()
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);

    let (rows, form_rows) = {
        let form = state.manual_form.as_ref().unwrap();
        let mut rows: Vec<RListItem> = Vec::with_capacity(form.row_count());
        for (i, field) in form.fields.iter().enumerate() {
            let active = i == form.active;
            let label = i18n::t(locale, field.label);
            let value = if active && form.editing && field.kind != FieldKind::Picker {
                let c = form.cursor.min(field.value.len());
                format!("{}|{}", &field.value[..c], &field.value[c..])
            } else if has_cover
                && field.label == Message::FieldCoverPath
                && field.value.trim().is_empty()
            {
                format!(
                    "{}  ·  {}",
                    field.display(),
                    i18n::t(locale, Message::EditCoverPresent)
                )
            } else {
                field.display().to_string()
            };
            let marker = if active { "▐ " } else { "  " };
            let style = if active {
                Style::default().fg(theme.fg).bg(theme.selected_bg)
            } else {
                Style::default().fg(theme.fg)
            };
            rows.push(RListItem::new(Line::from(vec![
                Span::styled(format!("{}{:<16} ", marker, label), style),
                Span::styled(value, style),
            ])));
        }

        let save_active = form.is_save_row();
        let save_marker = if save_active { "▐ " } else { "  " };
        let save_style = if save_active {
            Style::default().fg(theme.fg).bg(theme.selected_bg)
        } else {
            Style::default().fg(theme.accent_for_tab(0))
        };
        let save_label = if is_edit {
            Message::EditSaveRow
        } else {
            Message::AddSaveRow
        };
        rows.push(RListItem::new(Line::from(Span::styled(
            format!("{}{}", save_marker, i18n::t(locale, save_label)),
            save_style,
        ))));

        (rows, form.fields.len())
    };

    f.render_widget(List::new(rows), chunks[0]);

    for i in 0..=form_rows {
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: chunks[0].x,
                y: chunks[0].y + i as u16,
                width: chunks[0].width,
                height: 1,
            },
            target: ClickTarget::FormField(i),
        });
    }

    let hint = if let Some(ref err) = state.add_error {
        format!("⚠ {}", err)
    } else if is_edit {
        i18n::t(locale, Message::EditManualHint).to_string()
    } else {
        i18n::t(locale, Message::AddManualHint).to_string()
    };
    f.render_widget(
        Paragraph::new(hint).style(if state.add_error.is_some() {
            theme.error_style()
        } else {
            theme.muted_style()
        }),
        chunks[1],
    );
}
