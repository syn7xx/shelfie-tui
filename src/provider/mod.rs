pub mod deezer;
pub mod film_ru;
pub mod wikipedia;

use serde::{Deserialize, Serialize};

use crate::tui::state::ItemType;

/// Metadata provider selected for an entity type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderName {
    #[serde(rename = "film-ru")]
    FilmRu,
    #[serde(rename = "tmdb")]
    Tmdb,
    #[serde(rename = "deezer")]
    Deezer,
    #[serde(rename = "musicbrainz")]
    MusicBrainz,
    #[serde(rename = "wikipedia")]
    Wikipedia,
    #[serde(rename = "openlibrary")]
    OpenLibrary,
}

impl ProviderName {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FilmRu => "film-ru",
            Self::Tmdb => "tmdb",
            Self::Deezer => "deezer",
            Self::MusicBrainz => "musicbrainz",
            Self::Wikipedia => "wikipedia",
            Self::OpenLibrary => "openlibrary",
        }
    }

    pub fn default_for(item_type: ItemType) -> Self {
        match item_type {
            ItemType::Movie => Self::FilmRu,
            ItemType::Cd => Self::Deezer,
            ItemType::Game => Self::Wikipedia,
            ItemType::Book => Self::Wikipedia,
        }
    }

    /// Providers available for a given entity type, in cycling order.
    pub fn available_for(item_type: ItemType) -> &'static [Self] {
        match item_type {
            ItemType::Movie => &[Self::FilmRu, Self::Tmdb],
            ItemType::Cd => &[Self::Deezer, Self::MusicBrainz],
            ItemType::Game => &[Self::Wikipedia],
            ItemType::Book => &[Self::Wikipedia, Self::OpenLibrary],
        }
    }
}

impl std::str::FromStr for ProviderName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "film-ru" => Ok(Self::FilmRu),
            "tmdb" => Ok(Self::Tmdb),
            "deezer" => Ok(Self::Deezer),
            "musicbrainz" => Ok(Self::MusicBrainz),
            "wikipedia" => Ok(Self::Wikipedia),
            "openlibrary" => Ok(Self::OpenLibrary),
            _ => Err(format!("unknown provider: {s}")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub title: String,
    pub year: Option<String>,
    pub url: String,
    pub original_title: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MovieData {
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub runtime_min: Option<i32>,
    pub countries: Vec<String>,
    pub genres: Vec<String>,
    pub director: Option<String>,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CdData {
    pub title: String,
    pub artist: Option<String>,
    pub year: Option<i32>,
    pub album_type: Option<String>,
    pub label: Option<String>,
    pub genres: Vec<String>,
    pub deezer_id: Option<i64>,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GameData {
    pub title: String,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct BookData {
    pub title: String,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub subjects: Vec<String>,
    pub publisher: Option<String>,
    pub pages: Option<i32>,
    pub isbn: Option<String>,
    pub cover_url: Option<String>,
}
