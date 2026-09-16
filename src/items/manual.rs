use std::str::FromStr;

use sqlx::SqlitePool;

use crate::db;
use crate::db::models::{BookDetails, CdDetails, GameDetails, MovieDetails};
use crate::i18n::{self, Locale, Message};
use crate::tui::state::{FormContext, ItemType, ManualForm};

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

fn num(v: Option<i32>) -> String {
    v.map(|n| n.to_string()).unwrap_or_default()
}

/// Build an edit-context form pre-filled from an existing library record.
pub fn load_form(
    db: &SqlitePool,
    rt: &tokio::runtime::Runtime,
    id: &str,
) -> Result<ManualForm, ManualError> {
    let item = rt
        .block_on(db::queries::get_item(db, id))
        .map_err(|e| ManualError::Db(e.to_string()))?
        .ok_or_else(|| ManualError::Db(format!("item {id} not found")))?;

    let item_type = ItemType::from_str(&item.item_type).unwrap_or(ItemType::Movie);
    let has_cover = rt
        .block_on(db::queries::get_cover(db, id))
        .map_err(|e| ManualError::Db(e.to_string()))?
        .is_some();

    let mut form = ManualForm::new(item_type, item.title.clone());
    form.context = FormContext::Edit {
        item_id: id.to_string(),
        has_cover,
    };
    form.set_value(
        Message::FieldOriginalTitle,
        item.original_title.as_deref().unwrap_or(""),
    );
    form.set_value(Message::FieldYear, &num(item.year));
    form.set_value(
        Message::FieldDescription,
        item.description.as_deref().unwrap_or(""),
    );

    match item_type {
        ItemType::Movie => {
            let d = rt
                .block_on(db::queries::get_movie_details(db, id))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if let Some(d) = d {
                form.set_picker(Message::FieldEdition, d.edition_type.as_deref());
                form.set_value(Message::FieldRuntime, &num(d.runtime_min));
                form.set_value(Message::FieldDirector, d.director.as_deref().unwrap_or(""));
                form.set_value(
                    Message::FieldCountries,
                    d.countries.as_deref().unwrap_or(""),
                );
                form.set_value(Message::FieldGenres, d.genres.as_deref().unwrap_or(""));
            }
        }
        ItemType::Game => {
            let d = rt
                .block_on(db::queries::get_game_details(db, id))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if let Some(d) = d {
                form.set_picker(Message::FieldPlatform, d.platform.as_deref());
                form.set_value(
                    Message::FieldDeveloper,
                    d.developer.as_deref().unwrap_or(""),
                );
                form.set_value(
                    Message::FieldPublisher,
                    d.publisher.as_deref().unwrap_or(""),
                );
            }
        }
        ItemType::Book => {
            let d = rt
                .block_on(db::queries::get_book_details(db, id))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if let Some(d) = d {
                form.set_value(Message::FieldAuthor, d.author.as_deref().unwrap_or(""));
                form.set_value(Message::FieldPages, &num(d.pages));
                form.set_value(
                    Message::FieldPublisher,
                    d.publisher.as_deref().unwrap_or(""),
                );
                form.set_value(Message::FieldIsbn, d.isbn.as_deref().unwrap_or(""));
                form.set_value(Message::FieldGenres, d.genres.as_deref().unwrap_or(""));
            }
        }
        ItemType::Cd => {
            let d = rt
                .block_on(db::queries::get_cd_details(db, id))
                .map_err(|e| ManualError::Db(e.to_string()))?;
            if let Some(d) = d {
                form.set_value(Message::FieldArtist, d.artist.as_deref().unwrap_or(""));
                form.set_value(
                    Message::FieldAlbumType,
                    d.album_type.as_deref().unwrap_or(""),
                );
                form.set_value(Message::FieldLabel, d.label.as_deref().unwrap_or(""));
                form.set_value(
                    Message::FieldCatalogNumber,
                    d.catalog_number.as_deref().unwrap_or(""),
                );
                form.set_value(Message::FieldFormat, d.cd_format.as_deref().unwrap_or(""));
                form.set_value(Message::FieldDiscCount, &num(d.disc_count));
                form.set_value(Message::FieldGenres, d.genres.as_deref().unwrap_or(""));
            }
        }
    }

    Ok(form)
}

fn duplicate(title: &str, platform: Option<String>) -> ManualError {
    ManualError::Duplicate {
        title: title.to_string(),
        platform,
    }
}

fn db_err(e: sqlx::Error) -> ManualError {
    ManualError::Db(e.to_string())
}

/// Values shared by every item type, read from the form.
struct CommonFields {
    title: String,
    original: Option<String>,
    year: Option<i32>,
    description: Option<String>,
    cover: Option<Vec<u8>>,
}

/// Read and validate the fields common to all types.
fn collect(form: &ManualForm) -> Result<CommonFields, ManualError> {
    let title = form.text(Message::FieldTitle).trim().to_string();
    if title.is_empty() {
        return Err(ManualError::EmptyTitle);
    }
    Ok(CommonFields {
        title,
        original: opt(form.text(Message::FieldOriginalTitle)),
        year: parse_num(form, Message::FieldYear)?,
        description: opt(form.text(Message::FieldDescription)),
        cover: load_cover(form.text(Message::FieldCoverPath))?,
    })
}

fn movie_details_from(form: &ManualForm) -> Result<MovieDetails, ManualError> {
    Ok(MovieDetails {
        item_id: String::new(),
        runtime_min: parse_num(form, Message::FieldRuntime)?,
        countries: opt(form.text(Message::FieldCountries)),
        genres: opt(form.text(Message::FieldGenres)),
        edition_type: form.picker_value(Message::FieldEdition).map(str::to_string),
        director: opt(form.text(Message::FieldDirector)),
    })
}

fn game_details_from(form: &ManualForm) -> Result<GameDetails, ManualError> {
    Ok(GameDetails {
        item_id: String::new(),
        platform: form
            .picker_value(Message::FieldPlatform)
            .map(str::to_string),
        developer: opt(form.text(Message::FieldDeveloper)),
        publisher: opt(form.text(Message::FieldPublisher)),
        // Game genres/modes are not managed by the form (see change design).
        genres: None,
        modes: None,
        cover_url: None,
    })
}

fn book_details_from(form: &ManualForm) -> Result<BookDetails, ManualError> {
    Ok(BookDetails {
        item_id: String::new(),
        author: opt(form.text(Message::FieldAuthor)),
        pages: parse_num(form, Message::FieldPages)?,
        publisher: opt(form.text(Message::FieldPublisher)),
        isbn: opt(form.text(Message::FieldIsbn)),
        genres: opt(form.text(Message::FieldGenres)),
    })
}

fn cd_details_from(form: &ManualForm) -> Result<CdDetails, ManualError> {
    Ok(CdDetails {
        item_id: String::new(),
        artist: opt(form.text(Message::FieldArtist)),
        album_type: opt(form.text(Message::FieldAlbumType)),
        label: opt(form.text(Message::FieldLabel)),
        catalog_number: opt(form.text(Message::FieldCatalogNumber)),
        cd_format: opt(form.text(Message::FieldFormat)),
        disc_count: parse_num(form, Message::FieldDiscCount)?,
        genres: opt(form.text(Message::FieldGenres)),
        // Unmanaged columns are preserved by `update_cd`; `create_cd` defaults them.
        countries: None,
        deezer_id: None,
        rating: None,
        comment: None,
    })
}

/// Create a library entry from a manual form, without any network access.
pub fn save_manual(
    db: &SqlitePool,
    rt: &tokio::runtime::Runtime,
    form: &ManualForm,
) -> Result<(), ManualError> {
    let c = collect(form)?;

    match form.item_type {
        ItemType::Movie => {
            let details = movie_details_from(form)?;
            if rt
                .block_on(db::queries::find_duplicate_movie(
                    db, &c.title, c.year, None,
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, None));
            }
            let item = rt
                .block_on(db::queries::create_movie(
                    db,
                    &c.title,
                    c.original.as_deref(),
                    c.year,
                    c.description.as_deref(),
                    &details,
                ))
                .map_err(db_err)?;
            save_cover_if(db, rt, &item.id, c.cover);
        }
        ItemType::Game => {
            let details = game_details_from(form)?;
            let platform = details.platform.clone().unwrap_or_default();
            if rt
                .block_on(db::queries::find_duplicate_game(
                    db, &c.title, &platform, None,
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, Some(platform)));
            }
            let item = rt
                .block_on(db::queries::create_game(
                    db,
                    &c.title,
                    c.original.as_deref(),
                    c.year,
                    c.description.as_deref(),
                    &details,
                ))
                .map_err(db_err)?;
            save_cover_if(db, rt, &item.id, c.cover);
        }
        ItemType::Book => {
            let details = book_details_from(form)?;
            if rt
                .block_on(db::queries::find_duplicate_book(
                    db,
                    &c.title,
                    details.author.as_deref(),
                    None,
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, None));
            }
            let item = rt
                .block_on(db::queries::create_book(
                    db,
                    &c.title,
                    c.original.as_deref(),
                    c.year,
                    c.description.as_deref(),
                    &details,
                ))
                .map_err(db_err)?;
            save_cover_if(db, rt, &item.id, c.cover);
        }
        ItemType::Cd => {
            let details = cd_details_from(form)?;
            if rt
                .block_on(db::queries::find_duplicate_cd(db, &c.title, c.year, None))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, None));
            }
            let item = rt
                .block_on(db::queries::create_cd(
                    db,
                    &c.title,
                    c.original.as_deref(),
                    c.year,
                    c.description.as_deref(),
                    &details,
                ))
                .map_err(db_err)?;
            save_cover_if(db, rt, &item.id, c.cover);
        }
    }
    Ok(())
}

/// Update an existing library entry from a manual form, without network access.
///
/// `id` identifies the record being edited; the duplicate check excludes it so
/// saving without changing the key fields is not treated as a duplicate.
pub fn update_manual(
    db: &SqlitePool,
    rt: &tokio::runtime::Runtime,
    id: &str,
    form: &ManualForm,
) -> Result<(), ManualError> {
    let c = collect(form)?;

    match form.item_type {
        ItemType::Movie => {
            let details = movie_details_from(form)?;
            if rt
                .block_on(db::queries::find_duplicate_movie(
                    db,
                    &c.title,
                    c.year,
                    Some(id),
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, None));
            }
            rt.block_on(db::queries::update_movie(
                db,
                id,
                &c.title,
                c.original.as_deref(),
                c.year,
                c.description.as_deref(),
                &details,
            ))
            .map_err(db_err)?;
            save_cover_if(db, rt, id, c.cover);
        }
        ItemType::Game => {
            let details = game_details_from(form)?;
            let platform = details.platform.clone().unwrap_or_default();
            if rt
                .block_on(db::queries::find_duplicate_game(
                    db,
                    &c.title,
                    &platform,
                    Some(id),
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, Some(platform)));
            }
            rt.block_on(db::queries::update_game(
                db,
                id,
                &c.title,
                c.original.as_deref(),
                c.year,
                c.description.as_deref(),
                &details,
            ))
            .map_err(db_err)?;
            save_cover_if(db, rt, id, c.cover);
        }
        ItemType::Book => {
            let details = book_details_from(form)?;
            if rt
                .block_on(db::queries::find_duplicate_book(
                    db,
                    &c.title,
                    details.author.as_deref(),
                    Some(id),
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, None));
            }
            rt.block_on(db::queries::update_book(
                db,
                id,
                &c.title,
                c.original.as_deref(),
                c.year,
                c.description.as_deref(),
                &details,
            ))
            .map_err(db_err)?;
            save_cover_if(db, rt, id, c.cover);
        }
        ItemType::Cd => {
            let details = cd_details_from(form)?;
            if rt
                .block_on(db::queries::find_duplicate_cd(
                    db,
                    &c.title,
                    c.year,
                    Some(id),
                ))
                .map_err(db_err)?
                .is_some()
            {
                return Err(duplicate(&c.title, None));
            }
            rt.block_on(db::queries::update_cd(
                db,
                id,
                &c.title,
                c.original.as_deref(),
                c.year,
                c.description.as_deref(),
                &details,
            ))
            .map_err(db_err)?;
            save_cover_if(db, rt, id, c.cover);
        }
    }
    Ok(())
}
