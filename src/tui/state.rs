use std::str::FromStr;
use std::time::Instant;

use ratatui::layout::Rect;

use crate::i18n::Locale;

/// Type-safe item category — replaces string literals "movie"/"cd"/"game"/"book".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Movie,
    Book,
    Game,
    Cd,
}

impl FromStr for ItemType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "movie" => Ok(Self::Movie),
            "book" => Ok(Self::Book),
            "game" => Ok(Self::Game),
            "cd" => Ok(Self::Cd),
            _ => Err(format!("unknown item type: {s}")),
        }
    }
}

impl ItemType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::Book => "book",
            Self::Game => "game",
            Self::Cd => "cd",
        }
    }

    pub fn is_detailed(&self) -> bool {
        matches!(self, Self::Movie | Self::Book | Self::Cd | Self::Game)
    }
}

/// Floating toast notification.
#[derive(Clone, Debug)]
pub struct Notification {
    pub message: String,
    pub level: NotificationLevel,
    pub created_at: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationLevel {
    Success,
    Warning,
    Error,
}

pub struct UiState {
    pub active_tab: usize,
    pub status_filter: String,
    pub selected: usize,
    pub scroll: usize,
    pub search_query: String,
    pub search_active: bool,
    pub screen: ActiveScreen,
    // Add via provider search
    pub add_query: String,
    pub add_cursor: usize,
    pub add_results: Vec<AddResult>,
    pub add_selected: usize,
    pub add_scroll: usize,
    pub add_searching: bool,
    pub add_searched: bool,
    pub add_pending: Option<AddResult>,
    pub add_error: Option<String>,
    // Detail view
    pub detail_id: String,
    pub detail_rating_input: bool,
    pub detail_rating_val: String,
    pub detail_delete_confirm: bool,
    /// Mouse-click regions populated during rendering, cleared on next render.
    pub click_regions: Vec<ClickRegion>,
    /// Which tab the mouse is currently hovering over (None = no tab).
    pub hovered_tab: Option<usize>,
    /// Active interface language.
    pub locale: Locale,
    // Settings screen
    pub settings_section: usize,
    pub settings_cursor: usize,
    pub settings_editing_key: bool,
    pub settings_key_val: String,
    pub backup_path: String,
    pub backup_editing: bool,
    pub backup_edit_val: String,
    pub backup_dialog_open: bool,
    pub backup_dialog_selected: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveScreen {
    Library,
    AddItem,
    Detail,
    Help,
    Settings,
}

#[derive(Debug, Clone)]
pub struct AddResult {
    pub title: String,
    pub year: Option<String>,
    pub url: String,
    pub original_title: Option<String>,
    pub country: Option<String>,
}

pub struct DetailData {
    pub title: String,
    pub year: Option<i32>,
    pub status: String,
    pub rating: Option<i32>,
    pub description: Option<String>,
    pub runtime: Option<i32>,
    pub countries: String,
    pub genres: String,
    pub director: Option<String>,
    pub edition: Option<String>,
    pub item_type: ItemType,
    // CD-specific
    pub cd_artist: Option<String>,
    pub cd_album_type: Option<String>,
    pub cd_label: Option<String>,
    pub cd_format: Option<String>,
    pub cd_genres: Option<String>,
    // Game-specific
    pub game_platform: Option<String>,
    pub game_developer: Option<String>,
    pub game_publisher: Option<String>,
    // Book-specific
    pub book_author: Option<String>,
    pub book_publisher: Option<String>,
    pub book_isbn: Option<String>,
    pub book_pages: Option<i32>,
    pub book_genres: Option<String>,
    pub has_cover: bool,
}

pub struct ListItem {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub status: String,
    pub rating: Option<i32>,
    pub edition: Option<String>,
    // CD-specific
    pub artist: Option<String>,
    pub album_type: Option<String>,
    // Game-specific
    pub platform: Option<String>,
    // Book-specific
    pub book_author: Option<String>,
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
            add_query: String::new(),
            add_cursor: 0,
            add_results: Vec::new(),
            add_selected: 0,
            add_scroll: 0,
            add_searching: false,
            add_searched: false,
            add_pending: None,
            add_error: None,
            detail_id: String::new(),
            detail_rating_input: false,
            detail_rating_val: String::new(),
            detail_delete_confirm: false,
            click_regions: Vec::new(),
            hovered_tab: None,
            locale: Locale::Ru,
            settings_section: 0,
            settings_cursor: 0,
            settings_editing_key: false,
            settings_key_val: String::new(),
            backup_path: "~/.shelfie-tui/backup.json".into(),
            backup_editing: false,
            backup_edit_val: String::new(),
            backup_dialog_open: false,
            backup_dialog_selected: 1,
        }
    }
}

/// A clickable UI region.
#[derive(Debug, Clone)]
pub struct ClickRegion {
    pub area: Rect,
    pub target: ClickTarget,
}

/// What element was clicked.
#[derive(Debug, Clone)]
pub enum ClickTarget {
    /// Switch to tab at index
    Tab(usize),
    /// Select list item at index
    ListItem(usize),
    /// Select add-item search result at index
    AddResult(usize),
    /// Select picker option at index (edition/platform)
    PickerOption(usize),
    /// Close current screen (back)
    Close,
    /// Confirm delete (y)
    ConfirmDelete,
    /// Cancel delete (n)
    CancelDelete,
    /// Select settings category at index
    SettingsSection(usize),
    /// Select settings option at index
    SettingsOption(usize),
    /// Select an import-mode dialog option (0=Replace, 1=Merge, 2=Cancel)
    ImportDialogOption(usize),
}

pub const ITEM_TYPES: [ItemType; 4] = [
    ItemType::Movie,
    ItemType::Book,
    ItemType::Game,
    ItemType::Cd,
];
pub const TAB_MOVIE: usize = 0;
pub const TAB_BOOK: usize = 1;
pub const TAB_GAME: usize = 2;
pub const TAB_CD: usize = 3;
pub const STATUS_FILTERS: [&str; 5] = ["all", "planned", "in_progress", "done", "dropped"];

pub const EDITIONS: [&str; 3] = ["DVD", "Blu-ray", "4K UHD"];

pub const PLATFORMS: [&str; 9] = [
    "PC",
    "PlayStation 5",
    "PlayStation 4",
    "PlayStation 3",
    "Xbox Series",
    "Xbox One",
    "Xbox 360",
    "Nintendo Switch",
    "Nintendo 3DS",
];

/// Map Cyrillic key (ЙЦУКЕН) to Latin QWERTY. Returns None if no mapping needed.
pub fn latin_key(c: char) -> Option<char> {
    match c {
        'й' => Some('q'),
        'ц' => Some('w'),
        'у' => Some('e'),
        'к' => Some('r'),
        'е' => Some('t'),
        'н' => Some('y'),
        'г' => Some('u'),
        'ш' => Some('i'),
        'щ' => Some('o'),
        'з' => Some('p'),
        'ф' => Some('a'),
        'ы' => Some('s'),
        'в' => Some('d'),
        'а' => Some('f'),
        'п' => Some('g'),
        'р' => Some('h'),
        'о' => Some('j'),
        'л' => Some('k'),
        'д' => Some('l'),
        'я' => Some('z'),
        'ч' => Some('x'),
        'с' => Some('c'),
        'м' => Some('v'),
        'и' => Some('b'),
        'т' => Some('n'),
        'ь' => Some('m'),
        'Й' => Some('Q'),
        'Ц' => Some('W'),
        'У' => Some('E'),
        'К' => Some('R'),
        'Е' => Some('T'),
        'Н' => Some('Y'),
        'Г' => Some('U'),
        'Ш' => Some('I'),
        'Щ' => Some('O'),
        'З' => Some('P'),
        'Ф' => Some('A'),
        'Ы' => Some('S'),
        'В' => Some('D'),
        'А' => Some('F'),
        'П' => Some('G'),
        'Р' => Some('H'),
        'О' => Some('J'),
        'Л' => Some('K'),
        'Д' => Some('L'),
        'Я' => Some('Z'),
        'Ч' => Some('X'),
        'С' => Some('C'),
        'М' => Some('V'),
        'И' => Some('B'),
        'Т' => Some('N'),
        'Ь' => Some('M'),
        _ => None,
    }
}
