pub struct UiState {
    /// 0=Movies, 1=Books, 2=Games, 3=Music
    pub active_tab: usize,
    /// "all", "planned", "in_progress", "done", "dropped"
    pub status_filter: String,
    /// Currently selected row index
    pub selected: usize,
    /// Scroll offset for the list
    pub scroll: usize,
    /// Search query (active when / is pressed)
    pub search_query: String,
    /// Whether search input is active
    pub search_active: bool,
    /// Current screen
    pub screen: ActiveScreen,
}

pub enum ActiveScreen {
    Library,
    Detail(String),
}

/// A lightweight display item
pub struct ListItem {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub status: String,
    pub rating: Option<i32>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            active_tab: 0,
            status_filter: "all".into(),
            selected: 0,
            scroll: 0,
            search_query: String::new(),
            search_active: false,
            screen: ActiveScreen::Library,
        }
    }
}

pub const TAB_NAMES: [&str; 4] = ["Movies", "Books", "Games", "Music"];

pub const ITEM_TYPES: [&str; 4] = ["movie", "book", "game", "cd"];

pub const STATUS_FILTERS: [&str; 5] = ["all", "planned", "in_progress", "done", "dropped"];

pub fn status_label(status: &str) -> &str {
    match status {
        "planned" => "planned",
        "in_progress" => "watching",
        "done" => "done",
        "dropped" => "dropped",
        _ => status,
    }
}
