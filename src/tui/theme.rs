use ratatui::style::Color;

pub struct Theme {
    #[allow(dead_code)]
    pub bg: Color,
    pub fg: Color,
    pub accent_movie: Color,
    pub accent_book: Color,
    pub accent_game: Color,
    pub accent_music: Color,
    pub status_planned: Color,
    pub status_in_progress: Color,
    pub status_done: Color,
    pub status_dropped: Color,
    pub selected_bg: Color,
    #[allow(dead_code)]
    pub tab_active: Color,
    pub tab_inactive: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg: Color::Rgb(24, 24, 37),
            fg: Color::Rgb(200, 200, 220),
            accent_movie: Color::Rgb(230, 126, 34),   // orange
            accent_book: Color::Rgb(52, 152, 219),    // blue
            accent_game: Color::Rgb(46, 204, 113),    // green
            accent_music: Color::Rgb(155, 89, 182),   // purple
            status_planned: Color::Rgb(52, 152, 219), // blue
            status_in_progress: Color::Rgb(241, 196, 15), // yellow
            status_done: Color::Rgb(46, 204, 113),    // green
            status_dropped: Color::Rgb(149, 165, 166), // gray
            selected_bg: Color::Rgb(52, 52, 70),
            tab_active: Color::Rgb(155, 89, 182),
            tab_inactive: Color::Rgb(80, 80, 100),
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
}
