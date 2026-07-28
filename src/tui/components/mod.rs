use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Block, BorderType, Borders, Scrollbar, ScrollbarOrientation, ScrollbarState},
};

use crate::tui::theme::Theme;

pub fn render_scrollbar(
    f: &mut Frame,
    area: Rect,
    scroll: usize,
    total: usize,
    visible: usize,
    theme: &Theme,
) {
    if total <= visible {
        return;
    }
    let scrollbar = Scrollbar::default()
        .orientation(ScrollbarOrientation::VerticalRight)
        .style(Style::default().fg(theme.muted));
    let mut state = ScrollbarState::new(total).position(scroll);
    f.render_stateful_widget(scrollbar, area, &mut state);
}

pub fn render_modal_frame(f: &mut Frame, screen_area: Rect, title: &str, theme: &Theme) -> Rect {
    let w = 50u16.min(screen_area.width);
    let h = 8u16.min(screen_area.height);
    let x = (screen_area.width.saturating_sub(w)) / 2;
    let y = (screen_area.height.saturating_sub(h)) / 2;
    let area = Rect::new(screen_area.x + x, screen_area.y + y, w, h);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(title)
        .title_style(theme.header_style());
    f.render_widget(&block, area);
    block.inner(area)
}
