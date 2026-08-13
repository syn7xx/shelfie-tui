mod common;

use shelfie_tui::tui::{
    screens::{detail, help, library},
    state::UiState,
};

// ═══════════════════════════════════════════════════════════════════
// All themes render without panicking
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_library_renders_all_themes() {
    let themes = [
        shelfie_tui::tui::theme::Theme::tokyo_night(),
        shelfie_tui::tui::theme::Theme::catppuccin_mocha(),
        shelfie_tui::tui::theme::Theme::dracula(),
    ];
    let mut state = UiState::default();
    let items = common::make_movie_items();

    for theme in &themes {
        let text = common::draw(|f| {
            library::render(
                f,
                &mut state,
                &items,
                theme,
                f.area(),
                &common::make_config(),
            )
        });
        assert!(text.contains("Начало"), "movie visible in all themes");
    }
}

#[test]
fn test_help_renders_all_themes() {
    let themes = [
        shelfie_tui::tui::theme::Theme::tokyo_night(),
        shelfie_tui::tui::theme::Theme::catppuccin_mocha(),
        shelfie_tui::tui::theme::Theme::dracula(),
    ];
    let mut state = UiState::default();
    for theme in &themes {
        let text = common::draw(|f| help::render(f, &mut state, theme, f.area()));
        assert!(text.contains("Справка"), "help renders in all themes");
    }
}

#[test]
fn test_detail_renders_all_themes() {
    let themes = [
        shelfie_tui::tui::theme::Theme::tokyo_night(),
        shelfie_tui::tui::theme::Theme::catppuccin_mocha(),
        shelfie_tui::tui::theme::Theme::dracula(),
    ];
    let mut state = UiState::default();
    let detail = common::make_movie_detail();
    for theme in &themes {
        let text = common::draw(|f| {
            detail::render(
                f,
                &mut state,
                Some(&detail),
                theme,
                f.area(),
                &mut None,
                &mut None,
            )
        });
        assert!(text.contains("Начало"), "detail renders in all themes");
    }
}

// ═══════════════════════════════════════════════════════════════════
// Theme colors
// ═══════════════════════════════════════════════════════════════════

#[test]
fn test_theme_accent_colors_differ_per_tab() {
    let theme = common::make_theme();
    let colors: Vec<_> = (0..4).map(|t| theme.accent_for_tab(t)).collect();
    for i in 0..4 {
        for j in (i + 1)..4 {
            assert_ne!(colors[i], colors[j], "tab {} and {} have same color", i, j);
        }
    }
}

#[test]
fn test_theme_status_colors_differ() {
    let theme = common::make_theme();
    let statuses = ["planned", "in_progress", "done", "dropped"];
    let colors: Vec<_> = statuses.iter().map(|s| theme.status_color(s)).collect();
    for i in 0..colors.len() {
        for j in (i + 1)..colors.len() {
            assert_ne!(
                colors[i], colors[j],
                "status {} and {} same color",
                statuses[i], statuses[j]
            );
        }
    }
}

#[test]
fn test_theme_methods_no_panic() {
    let theme = common::make_theme();
    let _ = theme.header_style();
    let _ = theme.tab_active_style(0);
    let _ = theme.tab_inactive_style();
    let _ = theme.row_selected_style();
    let _ = theme.row_style(true);
    let _ = theme.row_style(false);
    let _ = theme.muted_style();
    let _ = theme.surface_style();
    let _ = theme.border_style();
    let _ = theme.error_style();
}
