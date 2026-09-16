use std::path::PathBuf;
use std::str::FromStr;
use std::time::Instant;

use ratatui::layout::Rect;

use crate::i18n::{Locale, Message};
use crate::tui::file_picker::{self, Entry, EntryKind};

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
    /// Add-screen mode (provider search vs manual/offline).
    pub add_mode: AddMode,
    /// Manual-entry form state, present while the manual mode is in use.
    pub manual_form: Option<ManualForm>,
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
    /// Cover file browser overlay, present while it is open.
    pub file_picker: Option<FilePicker>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveScreen {
    Library,
    AddItem,
    /// Editing an existing record through the shared item form.
    EditItem,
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

/// Add-screen mode: provider search or offline manual entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AddMode {
    #[default]
    Search,
    Manual,
}

/// Kind of a manual-entry form field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Number,
    Picker,
    /// Read-only path filled by the cover file browser, never typed.
    CoverPath,
}

/// A single row in the manual-entry form.
#[derive(Debug, Clone)]
pub struct FormField {
    pub label: Message,
    pub kind: FieldKind,
    pub options: &'static [&'static str],
    pub value: String,
    pub picker_index: usize,
}

impl FormField {
    fn new(label: Message, kind: FieldKind) -> Self {
        Self {
            label,
            kind,
            options: &[],
            value: String::new(),
            picker_index: 0,
        }
    }

    fn text(label: Message) -> Self {
        Self::new(label, FieldKind::Text)
    }

    fn number(label: Message) -> Self {
        Self::new(label, FieldKind::Number)
    }

    fn picker(label: Message, options: &'static [&'static str]) -> Self {
        let mut field = Self::new(label, FieldKind::Picker);
        field.options = options;
        field
    }

    fn cover_path(label: Message) -> Self {
        Self::new(label, FieldKind::CoverPath)
    }

    /// Value shown for this field (selected option for pickers).
    pub fn display(&self) -> &str {
        match self.kind {
            FieldKind::Picker => self.options.get(self.picker_index).copied().unwrap_or(""),
            _ => &self.value,
        }
    }
}

/// Whether the form creates a new entry or edits an existing one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormContext {
    Create,
    Edit { item_id: String, has_cover: bool },
}

impl FormContext {
    /// The id of the record being edited, if any.
    pub fn item_id(&self) -> Option<&str> {
        match self {
            Self::Edit { item_id, .. } => Some(item_id),
            Self::Create => None,
        }
    }

    /// Whether the form is editing a record that already has a cover.
    pub fn has_cover(&self) -> bool {
        matches!(
            self,
            Self::Edit {
                has_cover: true,
                ..
            }
        )
    }
}

/// State of the manual-entry form (offline add mode / edit mode).
#[derive(Debug, Clone)]
pub struct ManualForm {
    pub item_type: ItemType,
    pub fields: Vec<FormField>,
    /// Active row index; `fields.len()` is the trailing "Save" row.
    pub active: usize,
    pub editing: bool,
    pub cursor: usize,
    /// Whether saving creates a new entry or updates an existing one.
    pub context: FormContext,
}

impl ManualForm {
    /// Build a form for `item_type`, pre-filling the title with `title`.
    pub fn new(item_type: ItemType, title: String) -> Self {
        let mut form = Self {
            item_type,
            fields: Vec::new(),
            active: 0,
            editing: false,
            cursor: 0,
            context: FormContext::Create,
        };
        form.fields.push(FormField::text(Message::FieldTitle));
        form.fields
            .push(FormField::text(Message::FieldOriginalTitle));
        form.fields.push(FormField::number(Message::FieldYear));
        match item_type {
            ItemType::Movie => {
                form.fields
                    .push(FormField::picker(Message::FieldEdition, &EDITIONS));
                form.fields.push(FormField::number(Message::FieldRuntime));
                form.fields.push(FormField::text(Message::FieldDirector));
                form.fields.push(FormField::text(Message::FieldCountries));
                form.fields.push(FormField::text(Message::FieldGenres));
            }
            ItemType::Game => {
                form.fields
                    .push(FormField::picker(Message::FieldPlatform, &PLATFORMS));
                form.fields.push(FormField::text(Message::FieldDeveloper));
                form.fields.push(FormField::text(Message::FieldPublisher));
            }
            ItemType::Book => {
                form.fields.push(FormField::text(Message::FieldAuthor));
                form.fields.push(FormField::number(Message::FieldPages));
                form.fields.push(FormField::text(Message::FieldPublisher));
                form.fields.push(FormField::text(Message::FieldIsbn));
                form.fields.push(FormField::text(Message::FieldGenres));
            }
            ItemType::Cd => {
                form.fields.push(FormField::text(Message::FieldArtist));
                form.fields.push(FormField::text(Message::FieldAlbumType));
                form.fields.push(FormField::text(Message::FieldLabel));
                form.fields
                    .push(FormField::text(Message::FieldCatalogNumber));
                form.fields.push(FormField::text(Message::FieldFormat));
                form.fields.push(FormField::number(Message::FieldDiscCount));
                form.fields.push(FormField::text(Message::FieldGenres));
            }
        }
        form.fields.push(FormField::text(Message::FieldDescription));
        form.fields
            .push(FormField::cover_path(Message::FieldCoverPath));
        if let Some(i) = form.field_index(Message::FieldTitle) {
            form.fields[i].value = title;
        }
        form
    }

    pub fn field_index(&self, label: Message) -> Option<usize> {
        self.fields.iter().position(|f| f.label == label)
    }

    /// Raw text value of a field (empty for pickers).
    pub fn text(&self, label: Message) -> &str {
        self.field_index(label)
            .map(|i| self.fields[i].value.as_str())
            .unwrap_or("")
    }

    pub fn set_value(&mut self, label: Message, value: &str) {
        if let Some(i) = self.field_index(label) {
            self.fields[i].value = value.to_string();
        }
    }

    /// Select a picker option by value, falling back to the first option.
    pub fn set_picker(&mut self, label: Message, value: Option<&str>) {
        if let Some(i) = self.field_index(label) {
            if let Some(v) = value {
                if let Some(pos) = self.fields[i].options.iter().position(|o| *o == v) {
                    self.fields[i].picker_index = pos;
                }
            }
        }
    }

    /// Currently selected option of a picker field.
    pub fn picker_value(&self, label: Message) -> Option<&str> {
        let i = self.field_index(label)?;
        self.fields[i]
            .options
            .get(self.fields[i].picker_index)
            .copied()
    }

    /// Navigable rows including the trailing "Save" row.
    pub fn row_count(&self) -> usize {
        self.fields.len() + 1
    }

    pub fn is_save_row(&self) -> bool {
        self.active >= self.fields.len()
    }

    pub fn move_up(&mut self) {
        self.editing = false;
        if self.active == 0 {
            self.active = self.fields.len();
        } else {
            self.active -= 1;
        }
    }

    pub fn move_down(&mut self) {
        self.editing = false;
        if self.active >= self.fields.len() {
            self.active = 0;
        } else {
            self.active += 1;
        }
    }

    /// Advance the active picker to its next option (no-op on text fields).
    pub fn cycle_picker(&mut self) {
        if let Some(field) = self.fields.get_mut(self.active) {
            if field.kind == FieldKind::Picker && !field.options.is_empty() {
                field.picker_index = (field.picker_index + 1) % field.options.len();
            }
        }
    }
}

/// State of the cover file browser overlay.
#[derive(Debug, Clone)]
pub struct FilePicker {
    pub dir: PathBuf,
    pub entries: Vec<Entry>,
    pub selected: usize,
    pub scroll: usize,
    pub show_hidden: bool,
    /// Whether the user explicitly asked to preview the highlighted file.
    /// Reset on every navigation so browsing never triggers a decode.
    pub show_preview: bool,
    pub error: Option<String>,
}

impl FilePicker {
    /// Open the browser at `dir`, listing its contents.
    pub fn open(dir: PathBuf) -> Self {
        let mut picker = Self {
            dir,
            entries: Vec::new(),
            selected: 0,
            scroll: 0,
            show_hidden: false,
            show_preview: false,
            error: None,
        };
        picker.reload();
        picker
    }

    /// Re-read the current directory, keeping the hidden-files setting.
    pub fn reload(&mut self) {
        match file_picker::list_dir(&self.dir, self.show_hidden) {
            Ok(entries) => {
                self.entries = entries;
                self.error = None;
            }
            Err(e) => {
                self.entries.clear();
                self.error = Some(e.to_string());
            }
        }
        self.selected = 0;
        self.scroll = 0;
    }

    pub fn current(&self) -> Option<&Entry> {
        self.entries.get(self.selected)
    }

    /// Move the selection by `delta`, wrapping around and keeping `rows`
    /// visible starting at `scroll`.
    pub fn move_by(&mut self, delta: isize, rows: usize) {
        self.show_preview = false;
        let len = self.entries.len();
        if len == 0 {
            return;
        }
        let next = self.selected as isize + delta;
        if next < 0 {
            self.selected = len - 1;
            self.scroll = len.saturating_sub(rows.max(1));
        } else if next as usize >= len {
            self.selected = 0;
            self.scroll = 0;
        } else {
            self.selected = next as usize;
            let rows = rows.max(1);
            if self.selected < self.scroll {
                self.scroll = self.selected;
            } else if self.selected >= self.scroll + rows {
                self.scroll = self.selected + 1 - rows;
            }
        }
    }

    /// Enter the selected directory. Returns false when a file is selected.
    pub fn enter_selected_dir(&mut self) -> bool {
        self.show_preview = false;
        let Some(entry) = self.current() else {
            return false;
        };
        if !entry.is_dir() {
            return false;
        }
        self.dir = entry.path.clone();
        self.reload();
        true
    }

    /// Move to the parent directory. Returns false at the filesystem root.
    pub fn go_up(&mut self) -> bool {
        self.show_preview = false;
        let Some(parent) = self.dir.parent() else {
            return false;
        };
        self.dir = parent.to_path_buf();
        self.reload();
        true
    }

    /// The selected file path, if the selection is an image file.
    pub fn selected_file(&self) -> Option<PathBuf> {
        self.current()
            .filter(|e| e.kind == EntryKind::File)
            .map(|e| e.path.clone())
    }

    /// The image path to preview, if the selection is an image file.
    pub fn preview_target(&self) -> Option<PathBuf> {
        self.selected_file()
    }

    /// Toggle visibility of hidden entries and reload.
    pub fn toggle_hidden(&mut self) {
        self.show_preview = false;
        self.show_hidden = !self.show_hidden;
        self.reload();
    }

    /// Toggle the on-demand preview request for the highlighted file.
    pub fn toggle_preview(&mut self) {
        self.show_preview = !self.show_preview;
    }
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
            add_mode: AddMode::default(),
            manual_form: None,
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
            file_picker: None,
        }
    }
}

impl UiState {
    /// Open the add screen in search mode, clearing any previous add state.
    pub fn open_add_screen(&mut self) {
        self.add_query.clear();
        self.add_cursor = 0;
        self.add_results.clear();
        self.add_selected = 0;
        self.add_scroll = 0;
        self.add_searching = false;
        self.add_searched = false;
        self.add_pending = None;
        self.add_error = None;
        self.add_mode = AddMode::Search;
        self.manual_form = None;
    }

    /// Enter manual (offline) mode, building the form if needed and pre-filling
    /// the title from the current query.
    pub fn enter_add_manual(&mut self) {
        self.add_mode = AddMode::Manual;
        let item_type = ITEM_TYPES[self.active_tab];
        if self.manual_form.as_ref().map(|f| f.item_type) != Some(item_type) {
            self.manual_form = Some(ManualForm::new(item_type, self.add_query.clone()));
        }
        if !self.add_query.is_empty() {
            let query = self.add_query.clone();
            if let Some(form) = self.manual_form.as_mut() {
                form.set_value(Message::FieldTitle, &query);
            }
        }
    }

    /// Toggle between search and offline/manual mode.
    pub fn toggle_add_mode(&mut self) {
        match self.add_mode {
            AddMode::Search => self.enter_add_manual(),
            AddMode::Manual => self.add_mode = AddMode::Search,
        }
    }

    /// Move focus to a form row (clamped to included rows).
    pub fn focus_form_field(&mut self, idx: usize) {
        if let Some(form) = self.manual_form.as_mut() {
            if idx < form.row_count() {
                form.active = idx;
                form.editing = false;
            }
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
    /// Focus a manual-entry form row (last index is the "Save" row)
    FormField(usize),
    /// Select a row in the cover file browser
    FilePickerRow(usize),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(dir: &PathBuf, name: &str) {
        std::fs::write(dir.join(name), b"x").unwrap();
    }

    #[test]
    fn test_cover_field_uses_cover_path_kind() {
        let form = ManualForm::new(ItemType::Movie, String::new());
        let cover = form.field_index(Message::FieldCoverPath).unwrap();
        assert_eq!(form.fields[cover].kind, FieldKind::CoverPath);
        let title = form.field_index(Message::FieldTitle).unwrap();
        assert_eq!(form.fields[title].kind, FieldKind::Text);
    }

    #[test]
    fn test_picker_move_wraps_and_scrolls() {
        let tmp = tempfile::tempdir().unwrap();
        for i in 0..5 {
            touch(&tmp.path().to_path_buf(), &format!("f{i}.png"));
        }
        let mut picker = FilePicker::open(tmp.path().to_path_buf());
        // `..` plus 5 files.
        assert_eq!(picker.entries.len(), 6);

        picker.move_by(1, 3);
        assert_eq!(picker.selected, 1);
        picker.move_by(4, 3);
        assert_eq!(picker.selected, 5);
        assert_eq!(picker.scroll, 3);
        picker.move_by(1, 3);
        assert_eq!(picker.selected, 0);
        assert_eq!(picker.scroll, 0);
        picker.move_by(-1, 3);
        assert_eq!(picker.selected, 5);
    }

    #[test]
    fn test_picker_enters_directory_and_goes_up() {
        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        touch(&sub, "cover.png");

        let mut picker = FilePicker::open(tmp.path().to_path_buf());
        let dir_index = picker
            .entries
            .iter()
            .position(|e| e.kind == EntryKind::Dir)
            .unwrap();
        picker.selected = dir_index;
        assert!(picker.enter_selected_dir());
        assert_eq!(picker.dir, sub);
        assert!(picker.entries.iter().any(|e| e.name == "cover.png"));

        assert!(picker.go_up());
        assert_eq!(picker.dir, tmp.path());
    }

    #[test]
    fn test_picker_selected_file_only_for_files() {
        let tmp = tempfile::tempdir().unwrap();
        touch(&tmp.path().to_path_buf(), "cover.png");
        let mut picker = FilePicker::open(tmp.path().to_path_buf());
        // First row is `..`, not a file.
        assert!(picker.selected_file().is_none());
        let file_index = picker
            .entries
            .iter()
            .position(|e| e.kind == EntryKind::File)
            .unwrap();
        picker.selected = file_index;
        assert!(picker.selected_file().is_some());
        assert!(picker.preview_target().is_some());
        assert!(!picker.enter_selected_dir());
    }

    #[test]
    fn test_picker_toggle_hidden_reloads() {
        let tmp = tempfile::tempdir().unwrap();
        touch(&tmp.path().to_path_buf(), ".secret.png");
        touch(&tmp.path().to_path_buf(), "open.png");
        let mut picker = FilePicker::open(tmp.path().to_path_buf());
        assert!(!picker.entries.iter().any(|e| e.name == ".secret.png"));
        picker.toggle_hidden();
        assert!(picker.show_hidden);
        assert!(picker.entries.iter().any(|e| e.name == ".secret.png"));
    }

    #[test]
    fn test_picker_reports_unreadable_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("nope");
        let picker = FilePicker::open(missing);
        assert!(picker.entries.is_empty());
        assert!(picker.error.is_some());
    }

    #[test]
    fn test_picker_preview_is_opt_in_and_reset_on_navigation() {
        let tmp = tempfile::tempdir().unwrap();
        touch(&tmp.path().to_path_buf(), "a.png");
        touch(&tmp.path().to_path_buf(), "b.png");
        let mut picker = FilePicker::open(tmp.path().to_path_buf());

        assert!(!picker.show_preview, "preview starts off");
        picker.toggle_preview();
        assert!(picker.show_preview);

        picker.move_by(1, 3);
        assert!(
            !picker.show_preview,
            "navigation clears the preview request"
        );

        picker.toggle_preview();
        picker.toggle_hidden();
        assert!(!picker.show_preview, "hidden toggle clears the preview");
    }
}
