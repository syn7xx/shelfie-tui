use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::i18n::{self, Locale, Message};
use crate::tui::state::{ClickRegion, ClickTarget, FieldKind, ManualForm, UiState};
use crate::tui::text;
use crate::tui::theme::Theme;

/// Width of the label column (chars).
const LABEL_W: usize = 16;
/// Column where the value text starts: marker (2) + label + separator (1).
const VALUE_INDENT: usize = 2 + LABEL_W + 1;
/// Maximum visible rows of the description block.
const DESC_MAX_ROWS: usize = 6;

/// Rendered body lines plus which field each line belongs to.
struct BodyLayout {
    rows: Vec<Line<'static>>,
    /// Field index for each rendered line.
    owner: Vec<usize>,
    /// `(start line, height)` for each field.
    spans: Vec<(usize, usize)>,
}

/// Render the manual-entry / edit form.
pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect) {
    let (is_edit, has_cover) = match state.manual_form.as_ref() {
        Some(form) => (form.context.item_id().is_some(), form.context.has_cover()),
        None => return,
    };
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

    state.click_regions.push(ClickRegion {
        area,
        target: ClickTarget::Close,
    });

    let chunks = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(inner);
    let body = chunks[0];
    let footer = chunks[1];

    let (mut layout, field_count, active) = {
        let Some(form) = state.manual_form.as_mut() else {
            return;
        };
        let layout = build_body(form, theme, locale, has_cover, body.width);
        (layout, form.fields.len(), form.active)
    };

    let view_h = body.height as usize;
    let top = if active < field_count {
        let (start, height) = layout.spans[active];
        compute_top(start, height, view_h, layout.rows.len())
    } else {
        layout.rows.len().saturating_sub(view_h)
    };

    let rows = std::mem::take(&mut layout.rows);
    f.render_widget(Paragraph::new(rows).scroll((top as u16, 0)), body);

    for line in top..(top + view_h).min(layout.owner.len()) {
        let field = layout.owner[line];
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: body.x,
                y: body.y + (line - top) as u16,
                width: body.width,
                height: 1,
            },
            target: ClickTarget::FormField(field),
        });
    }

    let hidden_rows = top > 0 || top + view_h < layout.owner.len();
    render_footer(f, state, theme, locale, is_edit, footer, hidden_rows);
}

fn build_body(
    form: &mut ManualForm,
    theme: &Theme,
    locale: Locale,
    has_cover: bool,
    width: u16,
) -> BodyLayout {
    let value_width = (width as usize).saturating_sub(VALUE_INDENT + 1).max(1);
    let active = form.active;
    let editing = form.editing;
    let cursor = form.cursor;
    let error_field = form.error_field;
    let scroll_col = form.scroll_col as usize;
    let scroll_row = form.scroll_row as usize;
    let context_has_cover = form.context.has_cover();

    let mut rows: Vec<Line<'static>> = Vec::new();
    let mut owner: Vec<usize> = Vec::new();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut new_scroll_row = scroll_row;
    let mut new_scroll_col = 0usize;

    for (i, field) in form.fields.iter().enumerate() {
        let is_active = i == active;
        let is_editing = is_active && editing;
        let start = rows.len();
        let base = field_style(theme, is_active, error_field == Some(i));
        let marker = if is_active { "▐ " } else { "  " };
        let label = i18n::t(locale, field.label);

        match field.kind {
            FieldKind::Description => {
                rows.push(Line::from(Span::styled(format!("{marker}{label}"), base)));
                owner.push(i);

                let lines = text::wrap_positions(&field.value, value_width);
                let row_h = DESC_MAX_ROWS.min(lines.len().max(1));
                let caret = if is_editing {
                    let char_col = text::byte_to_char(&field.value, cursor);
                    let (r, c) = text::locate(&lines, char_col);
                    Some((r, c))
                } else {
                    None
                };
                let mut top = scroll_row;
                if let Some((r, _)) = caret {
                    if r < top {
                        top = r;
                    } else if r >= top + row_h {
                        top = r + 1 - row_h;
                    }
                }
                top = top.min(lines.len().saturating_sub(row_h));
                if is_active {
                    new_scroll_row = top;
                }
                for (idx, line) in lines.iter().enumerate().skip(top).take(row_h) {
                    let caret_col = match caret {
                        Some((r, c)) if r == idx => Some(c),
                        _ => None,
                    };
                    let mut spans_v = vec![Span::styled(" ".repeat(VALUE_INDENT), base)];
                    spans_v.extend(cursor_spans(
                        &line.text,
                        caret_col,
                        base,
                        caret_style(theme),
                    ));
                    rows.push(Line::from(spans_v));
                    owner.push(i);
                }
            }
            FieldKind::Picker => {
                let value = format!("[ < {} > ]", field.display());
                rows.push(single_value_line(marker, label, &value, None, base, theme));
                owner.push(i);
            }
            FieldKind::CoverPath => {
                let raw = field.value.trim();
                let value = if raw.is_empty() {
                    i18n::t(locale, Message::CoverBrowse).to_string()
                } else {
                    format!("{}   {}", raw, i18n::t(locale, Message::CoverBrowse))
                };
                rows.push(single_value_line(marker, label, &value, None, base, theme));
                owner.push(i);
                if has_cover && raw.is_empty() && context_has_cover {
                    rows.push(Line::from(Span::styled(
                        format!(
                            "{}{}",
                            " ".repeat(VALUE_INDENT),
                            i18n::t(locale, Message::EditCoverPresent)
                        ),
                        theme.muted_style(),
                    )));
                    owner.push(i);
                }
            }
            FieldKind::Text | FieldKind::Number => {
                let (display, caret, col) = if is_editing {
                    let w = window_value(&field.value, cursor, value_width, scroll_col);
                    (w.text, Some(w.caret), w.start)
                } else {
                    (field.value.clone(), None, 0)
                };
                if is_active {
                    new_scroll_col = col;
                }
                rows.push(single_value_line(
                    marker, label, &display, caret, base, theme,
                ));
                owner.push(i);
            }
        }

        let height = (rows.len() - start).max(1);
        spans.push((start, height));
    }

    form.scroll_row = new_scroll_row as u16;
    form.scroll_col = new_scroll_col as u16;

    BodyLayout { rows, owner, spans }
}

/// A label + value line, with an optional caret inside the value.
fn single_value_line(
    marker: &str,
    label: &str,
    value: &str,
    caret: Option<usize>,
    base: Style,
    theme: &Theme,
) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!("{marker}{:<LABEL_W$} ", label, LABEL_W = LABEL_W),
        base,
    )];
    spans.extend(cursor_spans(value, caret, base, caret_style(theme)));
    Line::from(spans)
}

/// Split `text` into spans, styling the caret position specially.
fn cursor_spans(
    text: &str,
    caret: Option<usize>,
    base: Style,
    cursor: Style,
) -> Vec<Span<'static>> {
    let Some(c) = caret else {
        return vec![Span::styled(text.to_string(), base)];
    };
    let chars: Vec<char> = text.chars().collect();
    let c = c.min(chars.len());
    let before: String = chars[..c].iter().collect();
    let after: String = if c < chars.len() {
        chars[c + 1..].iter().collect()
    } else {
        String::new()
    };
    let mut spans = vec![Span::styled(before, base)];
    match chars.get(c) {
        Some(ch) => spans.push(Span::styled(ch.to_string(), cursor)),
        None => spans.push(Span::styled(" ".to_string(), cursor)),
    }
    if !after.is_empty() {
        spans.push(Span::styled(after, base));
    }
    spans
}

struct Window {
    text: String,
    caret: usize,
    start: usize,
}

/// Visible slice of a single-line value and the caret column within it.
fn window_value(value: &str, cursor: usize, width: usize, hint: usize) -> Window {
    let chars: Vec<char> = value.chars().collect();
    let caret = text::byte_to_char(value, cursor);
    let total = chars.len();
    let width = width.max(1);
    let mut start = hint.min(total);
    if caret < start {
        start = caret;
    }
    if caret >= start + width {
        start = caret + 1 - width;
    }
    let end = (start + width).min(total);
    Window {
        text: chars[start..end].iter().collect(),
        caret: caret - start,
        start,
    }
}

fn render_footer(
    f: &mut Frame,
    state: &mut UiState,
    theme: &Theme,
    locale: Locale,
    is_edit: bool,
    footer: Rect,
    hidden_rows: bool,
) {
    let confirm = state
        .manual_form
        .as_ref()
        .map(|f| f.confirm_cancel)
        .unwrap_or(false);
    let field_count = state
        .manual_form
        .as_ref()
        .map(|f| f.fields.len())
        .unwrap_or(0);

    // The discard prompt takes the whole footer; there is no save action then.
    if confirm {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                i18n::t(locale, Message::ConfirmDiscard),
                theme.error_style(),
            ))),
            footer,
        );
        return;
    }

    let line = if let Some(ref err) = state.add_error {
        Line::from(Span::styled(format!("⚠ {err}"), theme.error_style()))
    } else {
        let hint = if is_edit {
            i18n::t(locale, Message::EditManualHint)
        } else {
            i18n::t(locale, Message::AddManualHint)
        };
        let mut text = String::new();
        if hidden_rows {
            text.push_str(i18n::t(locale, Message::FormScrollHint));
            text.push_str("  ");
        }
        text.push_str(hint);
        Line::from(Span::styled(text, theme.muted_style()))
    };

    let save_label = if is_edit {
        Message::EditSaveRow
    } else {
        Message::AddSaveRow
    };
    let btn = format!(" [ F2/Shift+S  {} ]", i18n::t(locale, save_label));
    let btn_w = Line::from(btn.clone()).width() as u16;
    let active_save = state
        .manual_form
        .as_ref()
        .map(|f| f.is_save_row())
        .unwrap_or(false);
    let style = if active_save {
        Style::default().fg(theme.bg).bg(theme.accent_for_tab(0))
    } else {
        Style::default().fg(theme.accent_for_tab(0))
    };

    let cols = Layout::horizontal([Constraint::Min(0), Constraint::Length(btn_w)]).split(footer);
    f.render_widget(Paragraph::new(line), cols[0]);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(btn, style))),
        cols[1],
    );
    state.click_regions.push(ClickRegion {
        area: cols[1],
        target: ClickTarget::FormField(field_count),
    });
}

fn field_style(theme: &Theme, is_active: bool, is_error: bool) -> Style {
    if is_error {
        return theme.error_style();
    }
    if is_active {
        Style::default().fg(theme.fg).bg(theme.selected_bg)
    } else {
        Style::default().fg(theme.fg)
    }
}

fn caret_style(theme: &Theme) -> Style {
    Style::default().fg(theme.bg).bg(theme.fg)
}

fn compute_top(start: usize, height: usize, view_h: usize, total: usize) -> usize {
    if view_h == 0 || total <= view_h {
        return 0;
    }
    let mut top = start.saturating_add(height).saturating_sub(view_h);
    if start < top {
        top = start;
    }
    top.min(total - view_h)
}
