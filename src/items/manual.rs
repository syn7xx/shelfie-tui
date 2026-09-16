use sqlx::SqlitePool;

use crate::db;
use crate::db::models::{BookDetails, CdDetails, GameDetails, MovieDetails};
use crate::i18n::{self, Locale, Message};
use crate::tui::state::{ItemType, ManualForm};

/// Error produced while saving a manual (offline) entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManualError {
    /// The title field was empty.
    EmptyTitle,
    /// A numeric field could not be parsed.
    InvalidNumber { label: Message },
    /// The cover file could not be read.
    CoverRead(String),
    /// The cover file is not a decodable image.
    CoverImage(String),
    /// A database error occurred.
    Db(String),
    /// The item already exists in the library.
    Duplicate {
        title: String,
        platform: Option<String>,
    },
}

impl ManualError {
    /// Localized human-readable message (empty for `Duplicate`, which the UI
    /// renders through the shared duplicate warning).
    pub fn message(&self, locale: Locale) -> String {
        match self {
            Self::EmptyTitle => i18n::t(locale, Message::FormErrTitleRequired).to_string(),
            Self::InvalidNumber { label } => {
                i18n::fmt(locale, Message::FormErrNumber, i18n::t(locale, *label))
            }
            Self::CoverRead(e) => i18n::fmt(locale, Message::FormErrCoverRead, e),
            Self::CoverImage(p) => i18n::fmt(locale, Message::FormErrCoverImage, p),
            Self::Db(e) => i18n::fmt(locale, Message::ToastSaveFailed, e),
            Self::Duplicate { .. } => String::new(),
        }
    }
}

fn opt(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn parse_num(form: &ManualForm, label: Message) -> Result<Option<i32>, ManualError> {
    let raw = form.text(label).trim();
    if raw.is_empty() {
        return Ok(None);
    }
    raw.parse::<i32>()
        .map(Some)
        .map_err(|_| ManualError::InvalidNumber { label })
}

/// Read and validate a cover file, if a path was given.
fn load_cover(path: &str) -> Result<Option<Vec<u8>>, ManualError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let resolved = crate::backup::resolve_path(trimmed);
    let bytes = std::fs::read(&resolved).map_err(|e| ManualError::CoverRead(e.to_string()))?;
    image::load_from_memory(&bytes).map_err(|_| ManualError::CoverImage(resolved))?;
    Ok(Some(bytes))
}

fn save_cover_if(
    db: &SqlitePool,
    rt: &tokio::runtime::Runtime,
    item_id: &str,
    cover: Option<Vec<u8>>,
) {
    if let Some(bytes) = cover {
        let _ = rt.block_on(db::queries::save_cover(db, item_id, &bytes));
    }
}

fn duplicate(title: &str, platform: Option<String>) -> ManualError {
    ManualError::Duplicate {
        title: title.to_string(),
        platform,
    }
}

/// Create a library entry from a manual form, without any network access.
pub fn save_manual(
    db: &SqlitePool,
    rt: &tokio::runtime::Runtime,
    form: &ManualForm,
) -> Result<(), ManualError> {
    let title = form.text(Message::FieldTitle).trim().to_string();
    if title.is_empty() {
        return Err(ManualError::EmptyTitle);
    }
    let original = opt(form.text(Message::FieldOriginalTitle));
    let year = parse_num(form, Message::FieldYear)?;
    let description = opt(form.text(Message::FieldDescription));
    let cover = load_cover(form.text(Message::FieldCoverPath))?;

    match form.item_type {
        ItemType::Movie => {
            let exists = rt
                .block_on(db::queries::find_duplicate_movie(db, &title, year))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if exists.is_some() {
                return Err(duplicate(&title, None));
            }
            let details = MovieDetails {
                item_id: String::new(),
                runtime_min: parse_num(form, Message::FieldRuntime)?,
                countries: opt(form.text(Message::FieldCountries)),
                genres: opt(form.text(Message::FieldGenres)),
                edition_type: form.picker_value(Message::FieldEdition).map(str::to_string),
                director: opt(form.text(Message::FieldDirector)),
            };
            let item = rt
                .block_on(db::queries::create_movie(
                    db,
                    &title,
                    original.as_deref(),
                    year,
                    description.as_deref(),
                    &details,
                ))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            save_cover_if(db, rt, &item.id, cover);
        }
        ItemType::Game => {
            let platform = form
                .picker_value(Message::FieldPlatform)
                .unwrap_or("")
                .to_string();
            let exists = rt
                .block_on(db::queries::find_duplicate_game(db, &title, &platform))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if exists.is_some() {
                return Err(duplicate(&title, Some(platform.clone())));
            }
            let details = GameDetails {
                item_id: String::new(),
                platform: Some(platform),
                developer: opt(form.text(Message::FieldDeveloper)),
                publisher: opt(form.text(Message::FieldPublisher)),
                genres: opt(form.text(Message::FieldGenres)),
                modes: opt(form.text(Message::FieldModes)),
                cover_url: None,
            };
            let item = rt
                .block_on(db::queries::create_game(
                    db,
                    &title,
                    original.as_deref(),
                    year,
                    description.as_deref(),
                    &details,
                ))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            save_cover_if(db, rt, &item.id, cover);
        }
        ItemType::Book => {
            let author = opt(form.text(Message::FieldAuthor));
            let exists = rt
                .block_on(db::queries::find_duplicate_book(
                    db,
                    &title,
                    author.as_deref(),
                ))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if exists.is_some() {
                return Err(duplicate(&title, None));
            }
            let details = BookDetails {
                item_id: String::new(),
                author,
                pages: parse_num(form, Message::FieldPages)?,
                publisher: opt(form.text(Message::FieldPublisher)),
                isbn: opt(form.text(Message::FieldIsbn)),
                genres: opt(form.text(Message::FieldGenres)),
            };
            let item = rt
                .block_on(db::queries::create_book(
                    db,
                    &title,
                    original.as_deref(),
                    year,
                    description.as_deref(),
                    &details,
                ))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            save_cover_if(db, rt, &item.id, cover);
        }
        ItemType::Cd => {
            let exists = rt
                .block_on(db::queries::find_duplicate_cd(db, &title, year))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if exists.is_some() {
                return Err(duplicate(&title, None));
            }
            let details = CdDetails {
                item_id: String::new(),
                artist: opt(form.text(Message::FieldArtist)),
                album_type: opt(form.text(Message::FieldAlbumType)),
                label: opt(form.text(Message::FieldLabel)),
                catalog_number: opt(form.text(Message::FieldCatalogNumber)),
                cd_format: opt(form.text(Message::FieldFormat)),
                disc_count: parse_num(form, Message::FieldDiscCount)?,
                genres: opt(form.text(Message::FieldGenres)),
                countries: None,
                deezer_id: None,
                rating: None,
                comment: None,
            };
            let item = rt
                .block_on(db::queries::create_cd(
                    db,
                    &title,
                    original.as_deref(),
                    year,
                    description.as_deref(),
                    &details,
                ))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            save_cover_if(db, rt, &item.id, cover);
        }
    }
    Ok(())
}
