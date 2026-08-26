mod data;
mod general;
mod providers;
mod tabs;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

use crate::config::Config;
use crate::i18n::{self, Message};
use crate::tui::state::{ClickRegion, ClickTarget, UiState};
use crate::tui::theme::Theme;

const SECTIONS: usize = 5;

/// Marker shown before the currently selected row.
const MARKER: &str = "▸ ";

pub fn render(f: &mut Frame, state: &mut UiState, theme: &Theme, area: Rect, config: &Config) {
    let chunks = Layout::default()
        .constraints([Constraint::Min(3), Constraint::Length(1)])
        .split(area);

    let names = [
        i18n::t(config.language, Message::SectionGeneral),
        i18n::t(config.language, Message::SectionTabs),
        i18n::t(config.language, Message::SectionProviders),
        i18n::t(config.language, Message::SectionData),
        i18n::t(config.language, Message::SectionAbout),
    ];

    let title = format!(" ⚙ {} ", i18n::t(config.language, Message::SettingsTitle));
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(title)
        .title_style(theme.header_style());
    let inner = block.inner(chunks[0]);
    f.render_widget(block, chunks[0]);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 3), Constraint::Ratio(2, 3)])
        .split(inner);

    // Left panel: section list with a marker on the active section.
    let items: Vec<ListItem> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let (prefix, style) = if i == state.settings_section {
                (MARKER, theme.row_selected_style())
            } else {
                ("  ", Style::default().fg(theme.fg))
            };
            ListItem::new(Line::from(format!("{prefix}{name}"))).style(style)
        })
        .collect();
    f.render_widget(List::new(items), cols[0]);
    for i in 0..SECTIONS {
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: cols[0].x,
                y: cols[0].y + i as u16,
                width: cols[0].width,
                height: 1,
            },
            target: ClickTarget::SettingsSection(i),
        });
    }

    // Right panel: section content.
    match state.settings_section {
        0 => general::render(f, state, theme, cols[1], config),
        1 => tabs::render(f, state, theme, cols[1], config),
        2 => providers::render(f, state, theme, cols[1], config),
        3 => data::render(f, state, theme, cols[1], config),
        _ => render_about(f, theme, cols[1], config),
    }

    render_footer(f, theme, chunks[1], config);

    if state.backup_dialog_open {
        let inner = crate::tui::components::render_modal_frame(
            f,
            area,
            i18n::t(config.language, Message::ImportDialogTitle),
            theme,
        );
        let labels = [
            i18n::t(config.language, Message::ImportModeReplace),
            i18n::t(config.language, Message::ImportModeMerge),
            i18n::t(config.language, Message::ImportModeCancel),
        ];
        let rows: Vec<Line> = labels
            .iter()
            .enumerate()
            .map(|(i, label)| {
                let (prefix, style) = if i == state.backup_dialog_selected {
                    (MARKER, theme.row_selected_style())
                } else {
                    ("  ", Style::default().fg(theme.fg))
                };
                Line::from(Span::styled(format!("{prefix}{label}"), style))
            })
            .collect();
        f.render_widget(Paragraph::new(rows), inner);
        for (i, _) in labels.iter().enumerate() {
            state.click_regions.push(ClickRegion {
                area: Rect {
                    x: inner.x,
                    y: inner.y + i as u16,
                    width: inner.width,
                    height: 1,
                },
                target: ClickTarget::ImportDialogOption(i),
            });
        }
    }
}

/// Render a list of labeled options with cursor highlighting and click regions.
pub(super) fn render_options(
    f: &mut Frame,
    state: &mut UiState,
    theme: &Theme,
    area: Rect,
    options: &[(String, String)],
) {
    let rows: Vec<Line> = options
        .iter()
        .enumerate()
        .map(|(i, (label, value))| {
            let (prefix, style) = if i == state.settings_cursor {
                (MARKER, theme.row_selected_style())
            } else {
                ("  ", Style::default().fg(theme.fg))
            };
            Line::from(vec![
                Span::styled(format!("{prefix}{:<18}", label), style),
                Span::styled(value.clone(), style),
            ])
        })
        .collect();

    f.render_widget(Paragraph::new(rows), area);

    for (i, _) in options.iter().enumerate() {
        state.click_regions.push(ClickRegion {
            area: Rect {
                x: area.x,
                y: area.y + i as u16,
                width: area.width,
                height: 1,
            },
            target: ClickTarget::SettingsOption(i),
        });
    }
}

fn render_footer(f: &mut Frame, theme: &Theme, area: Rect, config: &Config) {
    let text = i18n::t(config.language, Message::HintFooter);
    f.render_widget(Paragraph::new(text).style(theme.muted_style()), area);
}

fn render_about(f: &mut Frame, theme: &Theme, area: Rect, config: &Config) {
    let version = i18n::t(config.language, Message::Version);
    let lines = vec![
        Line::from(Span::styled(" shelfie-tui", theme.header_style())),
        Line::from(Span::styled(
            format!("  {version}: {}", env!("CARGO_PKG_VERSION")),
            theme.muted_style(),
        )),
        Line::from(Span::styled(
            "  ~/.shelfie-tui/config.toml",
            theme.muted_style(),
        )),
    ];

    f.render_widget(Paragraph::new(lines), area);
}
