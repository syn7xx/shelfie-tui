use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::i18n::{self, Message};
use crate::tui::state::{ClickRegion, ClickTarget};
use crate::tui::theme::Theme;

pub fn render(f: &mut Frame, state: &mut crate::tui::state::UiState, theme: &Theme, area: Rect) {
    let locale = state.locale;
    let content: Vec<(String, Vec<(&'static str, String)>)> = vec![
        (
            i18n::t(locale, Message::HelpNavigation).to_string(),
            vec![
                ("↓ / ↑", i18n::t(locale, Message::HelpNavDownUp).to_string()),
                (
                    "PgUp / PgDn",
                    i18n::t(locale, Message::HelpNavPages).to_string(),
                ),
                (
                    "Home / End",
                    i18n::t(locale, Message::HelpNavHomeEnd).to_string(),
                ),
                ("← / →", i18n::t(locale, Message::HelpNavTabs).to_string()),
            ],
        ),
        (
            i18n::t(locale, Message::HelpActions).to_string(),
            vec![
                ("a", i18n::t(locale, Message::HelpActAdd).to_string()),
                ("Tab", i18n::t(locale, Message::HelpActManual).to_string()),
                ("e", i18n::t(locale, Message::HelpActEdit).to_string()),
                ("d", i18n::t(locale, Message::HelpActDelete).to_string()),
                ("s", i18n::t(locale, Message::HelpActStatus).to_string()),
                ("r", i18n::t(locale, Message::HelpActRating).to_string()),
                ("Enter", i18n::t(locale, Message::HelpActEnter).to_string()),
            ],
        ),
        (
            i18n::t(locale, Message::HelpSearchFilter).to_string(),
            vec![
                ("/", i18n::t(locale, Message::HelpSearch).to_string()),
                ("f", i18n::t(locale, Message::HelpFilter).to_string()),
                ("F", i18n::t(locale, Message::HelpResetFilter).to_string()),
            ],
        ),
        (
            i18n::t(locale, Message::HelpSystem).to_string(),
            vec![
                ("t", i18n::t(locale, Message::HelpTheme).to_string()),
                ("q / Esc", i18n::t(locale, Message::HelpQuit).to_string()),
            ],
        ),
        (
            i18n::t(locale, Message::HelpSettings).to_string(),
            vec![
                ("o", i18n::t(locale, Message::HelpOpenSettings).to_string()),
                ("← / →", i18n::t(locale, Message::HelpSection).to_string()),
                ("↑ / ↓", i18n::t(locale, Message::HelpOption).to_string()),
                (
                    "Enter / Space",
                    i18n::t(locale, Message::HelpChange).to_string(),
                ),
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
        for (key, desc) in keys {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:<20}", key),
                    Style::default().fg(theme.accent_for_tab(0)),
                ),
                Span::styled(desc.clone(), theme.muted_style()),
            ]));
        }
        lines.push(Line::from(""));
    }
    // Footer
    lines.push(Line::from(Span::styled(
        format!("  {}", i18n::t(locale, Message::HelpCloseHint)),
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
        .title(format!(" ? {} ", i18n::t(locale, Message::HelpTitle)))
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
