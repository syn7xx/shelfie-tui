mod book;
mod cd;
mod game;
mod helpers;
mod movie;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Borders, Paragraph},
};
use ratatui_image::{
    FilterType, Resize, StatefulImage, picker::Picker, protocol::StatefulProtocol,
};

use crate::i18n::{self, Locale, Message};
use crate::tui::components;
use crate::tui::state::{ClickRegion, ClickTarget, DetailData, ItemType, UiState};
use crate::tui::theme::Theme;

pub fn render(
    f: &mut Frame,
    state: &mut UiState,
    data: Option<&DetailData>,
    theme: &Theme,
    area: Rect,
    cover_picker: &mut Option<Picker>,
    cover_protocol: &mut Option<StatefulProtocol>,
) {
    // Delete confirmation modal
    if state.detail_delete_confirm {
        if let Some(d) = data {
            let inner = components::render_modal_frame(
                f,
                area,
                i18n::t(state.locale, Message::DetailDeleteTitle),
                theme,
            );
            let chunks = Layout::default()
                .constraints([Constraint::Length(2), Constraint::Length(1)])
                .split(inner);

            let msg = i18n::fmt(state.locale, Message::DetailDeleteConfirm, &d.title);
            f.render_widget(
                Paragraph::new(msg).style(theme.header_style()).centered(),
                chunks[0],
            );
            f.render_widget(
                Paragraph::new(i18n::t(state.locale, Message::DetailDeleteHint))
                    .style(theme.muted_style())
                    .centered(),
                chunks[1],
            );

            // Click regions: [y] on left, [n] on right
            let mid = inner.x + inner.width / 2;
            state.click_regions.push(ClickRegion {
                area: Rect {
                    x: inner.x,
                    y: chunks[1].y,
                    width: mid - inner.x,
                    height: 1,
                },
                target: ClickTarget::ConfirmDelete,
            });
            state.click_regions.push(ClickRegion {
                area: Rect {
                    x: mid,
                    y: chunks[1].y,
                    width: inner.width - (mid - inner.x),
                    height: 1,
                },
                target: ClickTarget::CancelDelete,
            });
        }
        return;
    }

    // Normal detail view
    let title_emoji = data.map_or("🎬", |d| match d.item_type {
        ItemType::Book => "📖",
        ItemType::Cd => "💿",
        ItemType::Game => "🎮",
        _ => "🎬",
    });
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(theme.border_style())
        .title(i18n::fmt(state.locale, Message::DetailTitle, title_emoji))
        .title_style(theme.header_style());
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Register close region on the detail area
    state.click_regions.push(ClickRegion {
        area,
        target: ClickTarget::Close,
    });

    if let Some(d) = data {
        let build_lines = |d: &DetailData, width: usize| match d.item_type {
            ItemType::Book => book::build_content(d, state, theme, width),
            ItemType::Cd => cd::build_content(d, state, theme, width),
            ItemType::Game => game::build_content(d, state, theme, width),
            _ => movie::build_content(d, state, theme, width),
        };

        // For movies and CDs with covers, split horizontally: [cover | text]
        let mut used_cover = false;
        if let Some(ref cover_path) = d.cover_path {
            if d.item_type.is_detailed() {
                let columns = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([
                        Constraint::Ratio(1, 3),
                        Constraint::Length(2),
                        Constraint::Min(0),
                    ])
                    .split(inner);

                // Cover image on the left with 1-cell padding
                let cover_area = Rect {
                    x: columns[0].x + 1,
                    y: columns[0].y + 1,
                    width: columns[0].width.saturating_sub(2),
                    height: columns[0].height.saturating_sub(2),
                };
                render_cover(
                    f,
                    cover_path,
                    &cover_area,
                    cover_picker,
                    cover_protocol,
                    state.locale,
                );

                // Text content next to cover, fixed width
                let inner_width = columns[2].width as usize;
                let lines = build_lines(d, inner_width);
                let constraints: Vec<Constraint> = lines.iter().map(|(c, _)| *c).collect();
                let chunks = Layout::default().constraints(constraints).split(columns[2]);
                for (i, (_, line)) in lines.iter().enumerate() {
                    if i < chunks.len() {
                        f.render_widget(Paragraph::new(line.clone()), chunks[i]);
                    }
                }
                used_cover = true;
            }
        }
        if !used_cover {
            let inner_width = inner.width as usize;
            let lines = build_lines(d, inner_width);

            let constraints: Vec<Constraint> = lines.iter().map(|(c, _)| *c).collect();
            let chunks = Layout::default().constraints(constraints).split(inner);

            for (i, (_, line)) in lines.iter().enumerate() {
                if i < chunks.len() {
                    f.render_widget(Paragraph::new(line.clone()), chunks[i]);
                }
            }
        }
    } else {
        f.render_widget(
            Paragraph::new(i18n::t(state.locale, Message::DetailLoading))
                .style(theme.muted_style()),
            inner,
        );
    }
}

fn render_cover(
    f: &mut Frame,
    _cover_path: &str,
    area: &Rect,
    _picker: &mut Option<Picker>,
    protocol: &mut Option<StatefulProtocol>,
    locale: Locale,
) {
    let protocol = match protocol {
        Some(p) => p,
        None => {
            render_cover_placeholder(f, area, locale);
            return;
        }
    };

    let resize = Resize::Scale(Some(FilterType::Triangle));
    let image = StatefulImage::default().resize(resize);
    f.render_stateful_widget(image, *area, protocol);
}

fn render_cover_placeholder(f: &mut Frame, area: &Rect, locale: Locale) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(i18n::t(locale, Message::DetailCoverPlaceholder));
    let inner = block.inner(*area);
    f.render_widget(block, *area);
    f.render_widget(
        Paragraph::new(i18n::t(locale, Message::DetailCoverPlaceholderBody))
            .style(Style::default().fg(Color::Gray))
            .centered(),
        inner,
    );
}
