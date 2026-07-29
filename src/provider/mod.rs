pub mod deezer;
pub mod film_ru;
pub mod openlibrary;
pub mod wikipedia;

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
    #[allow(dead_code)]
    pub track_count: Option<i32>,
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
#[allow(dead_code)]
pub struct BookData {
    pub title: String,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub subjects: Vec<String>,
    pub cover_url: Option<String>,
}
