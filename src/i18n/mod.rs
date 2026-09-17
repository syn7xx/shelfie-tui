mod en;
mod ru;

use serde::{Deserialize, Serialize};

use crate::tui::state::ItemType;

/// User-facing language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Locale {
    #[serde(rename = "ru")]
    #[default]
    Ru,
    #[serde(rename = "en")]
    En,
}

impl Locale {
    pub const ALL: [Locale; 2] = [Locale::Ru, Locale::En];

    pub fn next(&self) -> Self {
        let idx = Self::ALL.iter().position(|l| l == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    /// The language's own name (endonym), shown in the language picker.
    pub fn self_name(&self) -> &'static str {
        match self {
            Locale::Ru => "Русский",
            Locale::En => "English",
        }
    }
}

impl std::str::FromStr for Locale {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ru" => Ok(Self::Ru),
            "en" => Ok(Self::En),
            _ => Err(format!("unknown locale: {s}")),
        }
    }
}

/// Every user-facing string, keyed for translation.
///
/// Call sites reference a [`Message`], never a raw string, so adding a new
/// language only requires a new [`Locale`] variant and one `fn` below — no
/// call site changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    // Entity / tab labels
    Movies,
    Books,
    Games,
    Music,
    // Status labels
    StatusAll,
    StatusPlan,
    StatusDropped,
    Watching,
    Playing,
    Reading,
    Done,
    Completed,
    Read,
    // Library columns
    ColTitle,
    ColYear,
    ColStatus,
    ColEdition,
    ColAuthor,
    ColPlatform,
    ColArtist,
    ColType,
    // Library screen
    LibraryCount,
    EmptyState,
    EmptyHint,
    StatusBarCd,
    StatusBarFilter,
    StatusBarSearch,
    // Settings window
    SettingsTitle,
    SectionGeneral,
    SectionTabs,
    SectionProviders,
    SectionAbout,
    OptionTheme,
    OptionLanguage,
    On,
    Off,
    NotSet,
    TmdbApiKey,
    SectionData,
    OptionBackupPath,
    OptionExport,
    OptionImport,
    ImportDialogTitle,
    ImportModeReplace,
    ImportModeMerge,
    ImportModeCancel,
    Version,
    HintFooter,
    // Help screen
    HelpTitle,
    HelpNavigation,
    HelpActions,
    HelpSearchFilter,
    HelpSystem,
    HelpSettings,
    HelpNavDownUp,
    HelpNavPages,
    HelpNavHomeEnd,
    HelpNavTabs,
    HelpActAdd,
    HelpActManual,
    HelpActDelete,
    HelpActStatus,
    HelpActRating,
    HelpActEnter,
    HelpSearch,
    HelpFilter,
    HelpResetFilter,
    HelpTheme,
    HelpQuit,
    HelpOpenSettings,
    HelpSection,
    HelpOption,
    HelpChange,
    HelpCloseHint,
    // Toast / notifications
    ToastAdded,
    ToastDeleted,
    ToastSearchError,
    ToastMinOneTab,
    ToastSaveFailed,
    ToastExported,
    ToastExportFailed,
    ToastImported,
    ToastImportFailed,
    ToastPathEmpty,
    // Detail screen
    DetailTitle,
    DetailDeleteTitle,
    DetailDeleteConfirm,
    DetailDeleteHint,
    DetailLoading,
    DetailCoverPlaceholder,
    DetailCoverPlaceholderBody,
    SectionStatus,
    SectionInfo,
    DetailRuntime,
    DetailFooterStatus,
    DetailFooterCd,
    DetailPublisher,
    DetailIsbn,
    DetailPages,
    DetailGenres,
    DetailLabel,
    DetailFormat,
    // Add-item / search screen
    AddPlatformTitle,
    AddEditionTitle,
    AddMovieSearchTitle,
    AddBookSearchTitle,
    AddCdSearchTitle,
    AddSearching,
    AddNotFound,
    AddSearchHint,
    AddSelectHint,
    // Duplicate errors
    DupItem,
    DupWithPlatform,
    // Manual / offline add mode
    AddModeHint,
    AddManualTitle,
    AddManualHint,
    AddSaveRow,
    FieldTitle,
    FieldOriginalTitle,
    FieldYear,
    FieldDescription,
    FieldEdition,
    FieldRuntime,
    FieldDirector,
    FieldCountries,
    FieldGenres,
    FieldPlatform,
    FieldDeveloper,
    FieldPublisher,
    FieldAuthor,
    FieldPages,
    FieldIsbn,
    FieldArtist,
    FieldAlbumType,
    FieldLabel,
    FieldCatalogNumber,
    FieldFormat,
    FieldDiscCount,
    FieldCoverPath,
    FormErrTitleRequired,
    FormErrNumber,
    FormErrCoverRead,
    FormErrCoverImage,
    // Edit mode
    EditItemTitle,
    EditSaveRow,
    EditManualHint,
    EditCoverPresent,
    ConfirmDiscard,
    CoverBrowse,
    FormScrollHint,
    HelpActEdit,
    ToastUpdated,
    // Cover file browser
    PickerTitle,
    PickerEmpty,
    PickerErrRead,
    PickerHint,
    PickerNoPreview,
    PickerPreviewHint,
}

/// Translate a message key into the active language.
pub fn t(locale: Locale, key: Message) -> &'static str {
    match locale {
        Locale::Ru => ru::ru(key),
        Locale::En => en::en(key),
    }
}

/// Translate a message and substitute its single `{}` placeholder.
pub fn fmt(locale: Locale, key: Message, arg: &str) -> String {
    t(locale, key).replacen("{}", arg, 1)
}

/// Translate a message and substitute two `{}` placeholders in order.
pub fn fmt2(locale: Locale, key: Message, arg1: &str, arg2: &str) -> String {
    t(locale, key)
        .replacen("{}", arg1, 1)
        .replacen("{}", arg2, 1)
}

/// Localized plural tab name for an entity type.
pub fn item_label(locale: Locale, item_type: ItemType) -> &'static str {
    t(
        locale,
        match item_type {
            ItemType::Movie => Message::Movies,
            ItemType::Book => Message::Books,
            ItemType::Game => Message::Games,
            ItemType::Cd => Message::Music,
        },
    )
}

/// Localized status filter labels (`all`, `plan`, in-progress, done, dropped).
pub fn status_filter_labels(locale: Locale, item_type: ItemType) -> [&'static str; 5] {
    [
        t(locale, Message::StatusAll),
        t(locale, Message::StatusPlan),
        in_progress_label(locale, item_type),
        done_label(locale, item_type),
        t(locale, Message::StatusDropped),
    ]
}

/// Localize a status value (`planned`/`in_progress`/`done`/`dropped`).
pub fn status_label(locale: Locale, item_type: ItemType, status: &str) -> &str {
    match status {
        "planned" => t(locale, Message::StatusPlan),
        "in_progress" => in_progress_label(locale, item_type),
        "done" => done_label(locale, item_type),
        "dropped" => t(locale, Message::StatusDropped),
        _ => status,
    }
}

fn in_progress_label(locale: Locale, item_type: ItemType) -> &'static str {
    match item_type {
        ItemType::Book => t(locale, Message::Reading),
        ItemType::Game => t(locale, Message::Playing),
        _ => t(locale, Message::Watching),
    }
}

fn done_label(locale: Locale, item_type: ItemType) -> &'static str {
    match item_type {
        ItemType::Book => t(locale, Message::Read),
        ItemType::Game => t(locale, Message::Completed),
        _ => t(locale, Message::Done),
    }
}
