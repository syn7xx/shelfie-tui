use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThemeName {
    TokyoNight,
    Catppuccin,
    Dracula,
}

impl ThemeName {
    pub const ALL: [ThemeName; 3] = [
        ThemeName::TokyoNight,
        ThemeName::Catppuccin,
        ThemeName::Dracula,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeName::TokyoNight => "tokyo-night",
            ThemeName::Catppuccin => "catppuccin",
            ThemeName::Dracula => "dracula",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "catppuccin" => ThemeName::Catppuccin,
            "dracula" => ThemeName::Dracula,
            _ => ThemeName::TokyoNight,
        }
    }

    pub fn next(&self) -> Self {
        let idx = Self::ALL.iter().position(|t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

pub struct Theme {
    pub bg: Color,
    pub surface: Color,
    pub fg: Color,
    pub muted: Color,
    pub border: Color,
    pub accent_movie: Color,
    pub accent_book: Color,
    pub accent_game: Color,
    pub accent_music: Color,
    pub status_planned: Color,
    pub status_in_progress: Color,
    pub status_done: Color,
    pub status_dropped: Color,
    pub selected_bg: Color,
    pub tab_active: Color,
    pub tab_inactive: Color,
    pub success: Color,
    pub error: Color,
    pub header_bg: Color,
    pub row_alt_bg: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            // Tokyo Night palette
            bg: Color::Rgb(26, 27, 38),
            surface: Color::Rgb(36, 40, 59),
            fg: Color::Rgb(192, 202, 245),
            muted: Color::Rgb(86, 95, 137),
            border: Color::Rgb(59, 66, 97),
            accent_movie: Color::Rgb(255, 158, 100),
            accent_book: Color::Rgb(122, 162, 247),
            accent_game: Color::Rgb(158, 206, 106),
            accent_music: Color::Rgb(187, 154, 247),
            status_planned: Color::Rgb(122, 162, 247),
            status_in_progress: Color::Rgb(224, 175, 104),
            status_done: Color::Rgb(158, 206, 106),
            status_dropped: Color::Rgb(86, 95, 137),
            selected_bg: Color::Rgb(54, 74, 130),
            tab_active: Color::Rgb(192, 202, 245),
            tab_inactive: Color::Rgb(86, 95, 137),
            success: Color::Rgb(158, 206, 106),
            error: Color::Rgb(247, 118, 142),
            header_bg: Color::Rgb(36, 40, 59),
            row_alt_bg: Color::Rgb(30, 30, 46),
        }
    }
}

impl Theme {
    pub fn accent_for_tab(&self, tab: usize) -> Color {
        match tab {
            0 => self.accent_movie,
            1 => self.accent_book,
            2 => self.accent_game,
            3 => self.accent_music,
            _ => self.fg,
        }
    }

    pub fn status_color(&self, status: &str) -> Color {
        match status {
            "planned" => self.status_planned,
            "in_progress" => self.status_in_progress,
            "done" => self.status_done,
            "dropped" => self.status_dropped,
            _ => self.fg,
        }
    }

    pub fn header_style(&self) -> Style {
        Style::default().fg(self.fg).add_modifier(Modifier::BOLD)
    }

    pub fn tab_active_style(&self, tab: usize) -> Style {
        Style::default()
            .fg(self.accent_for_tab(tab))
            .add_modifier(Modifier::BOLD)
    }

    pub fn tab_inactive_style(&self) -> Style {
        Style::default().fg(self.tab_inactive)
    }

    pub fn row_selected_style(&self) -> Style {
        Style::default().bg(self.selected_bg).fg(self.fg)
    }

    pub fn row_style(&self, is_even: bool) -> Style {
        if is_even {
            Style::default().fg(self.fg)
        } else {
            Style::default().fg(self.fg).bg(self.row_alt_bg)
        }
    }

    pub fn muted_style(&self) -> Style {
        Style::default().fg(self.muted)
    }

    pub fn surface_style(&self) -> Style {
        Style::default().bg(self.surface).fg(self.fg)
    }

    pub fn border_style(&self) -> Style {
        Style::default().fg(self.border)
    }

    pub fn success_style(&self) -> Style {
        Style::default().fg(self.success)
    }

    pub fn error_style(&self) -> Style {
        Style::default().fg(self.error)
    }

    pub fn from_name(name: ThemeName) -> Self {
        match name {
            ThemeName::TokyoNight => Self::tokyo_night(),
            ThemeName::Catppuccin => Self::catppuccin_mocha(),
            ThemeName::Dracula => Self::dracula(),
        }
    }

    pub fn tokyo_night() -> Self {
        Self {
            bg: Color::Rgb(26, 27, 38),
            surface: Color::Rgb(36, 40, 59),
            fg: Color::Rgb(192, 202, 245),
            muted: Color::Rgb(86, 95, 137),
            border: Color::Rgb(59, 66, 97),
            accent_movie: Color::Rgb(255, 158, 100),
            accent_book: Color::Rgb(122, 162, 247),
            accent_game: Color::Rgb(158, 206, 106),
            accent_music: Color::Rgb(187, 154, 247),
            status_planned: Color::Rgb(122, 162, 247),
            status_in_progress: Color::Rgb(224, 175, 104),
            status_done: Color::Rgb(158, 206, 106),
            status_dropped: Color::Rgb(86, 95, 137),
            selected_bg: Color::Rgb(54, 74, 130),
            tab_active: Color::Rgb(192, 202, 245),
            tab_inactive: Color::Rgb(86, 95, 137),
            success: Color::Rgb(158, 206, 106),
            error: Color::Rgb(247, 118, 142),
            header_bg: Color::Rgb(36, 40, 59),
            row_alt_bg: Color::Rgb(30, 30, 46),
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            bg: Color::Rgb(30, 30, 46),
            surface: Color::Rgb(49, 50, 68),
            fg: Color::Rgb(205, 214, 244),
            muted: Color::Rgb(108, 112, 134),
            border: Color::Rgb(69, 71, 90),
            accent_movie: Color::Rgb(250, 179, 135),
            accent_book: Color::Rgb(137, 180, 250),
            accent_game: Color::Rgb(166, 227, 161),
            accent_music: Color::Rgb(203, 166, 247),
            status_planned: Color::Rgb(137, 180, 250),
            status_in_progress: Color::Rgb(249, 226, 175),
            status_done: Color::Rgb(166, 227, 161),
            status_dropped: Color::Rgb(108, 112, 134),
            selected_bg: Color::Rgb(69, 71, 90),
            tab_active: Color::Rgb(205, 214, 244),
            tab_inactive: Color::Rgb(108, 112, 134),
            success: Color::Rgb(166, 227, 161),
            error: Color::Rgb(243, 139, 168),
            header_bg: Color::Rgb(49, 50, 68),
            row_alt_bg: Color::Rgb(36, 36, 56),
        }
    }

    pub fn dracula() -> Self {
        Self {
            bg: Color::Rgb(40, 42, 54),
            surface: Color::Rgb(68, 71, 90),
            fg: Color::Rgb(248, 248, 242),
            muted: Color::Rgb(98, 114, 164),
            border: Color::Rgb(68, 71, 90),
            accent_movie: Color::Rgb(255, 184, 108),
            accent_book: Color::Rgb(139, 233, 253),
            accent_game: Color::Rgb(80, 250, 123),
            accent_music: Color::Rgb(189, 147, 249),
            status_planned: Color::Rgb(139, 233, 253),
            status_in_progress: Color::Rgb(241, 250, 140),
            status_done: Color::Rgb(80, 250, 123),
            status_dropped: Color::Rgb(98, 114, 164),
            selected_bg: Color::Rgb(68, 71, 90),
            tab_active: Color::Rgb(248, 248, 242),
            tab_inactive: Color::Rgb(98, 114, 164),
            success: Color::Rgb(80, 250, 123),
            error: Color::Rgb(255, 85, 85),
            header_bg: Color::Rgb(68, 71, 90),
            row_alt_bg: Color::Rgb(42, 44, 58),
        }
    }
}
