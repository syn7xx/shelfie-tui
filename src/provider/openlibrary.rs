use crate::error::AppError;
use crate::provider::{BookData, SearchResult};
use serde::Deserialize;

const BASE: &str = "https://openlibrary.org";

// ---- Search ----

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlSearchResponse {
    docs: Vec<OlSearchDoc>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlSearchDoc {
    key: String,
    title: String,
    author_name: Option<Vec<String>>,
    first_publish_year: Option<i32>,
    cover_i: Option<i64>,
}

pub async fn search(query: &str) -> Result<Vec<SearchResult>, AppError> {
    let url = format!(
        "{}/search.json?q={}&fields=key,title,author_name,first_publish_year,cover_i&limit=10",
        BASE,
        urlencoding::encode(query)
    );
    let resp = reqwest::get(&url)
        .await?
        .json::<OlSearchResponse>()
        .await
        .map_err(|e| AppError::Other(format!("OpenLibrary search: {e}")))?;

    Ok(resp
        .docs
        .into_iter()
        .map(|doc| SearchResult {
            title: doc.title,
            year: doc.first_publish_year.map(|y| y.to_string()),
            url: doc.key,
            // Use original_title for author display (" — Author Name")
            original_title: doc.author_name.map(|a| a.join(", ")),
            country: doc.cover_i.map(|id| id.to_string()),
        })
        .collect())
}

// ---- Details ----

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlWorkResponse {
    title: String,
    description: Option<OlTextValue>,
    subjects: Option<Vec<String>>,
    authors: Option<Vec<OlAuthorRole>>,
    covers: Option<Vec<i64>>,
    #[serde(rename = "first_publish_date")]
    first_publish_date: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlTextValue {
    value: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlAuthorRole {
    author: OlKeyRef,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlKeyRef {
    key: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct OlAuthorResponse {
    name: String,
}

fn parse_year(s: Option<&str>) -> Option<i32> {
    s.and_then(|s| s.split('-').next().and_then(|y| y.parse().ok()))
}

pub async fn get_details(work_key: &str) -> Result<BookData, AppError> {
    let url = format!("{}{}.json", BASE, work_key);
    let resp = reqwest::get(&url)
        .await?
        .json::<OlWorkResponse>()
        .await
        .map_err(|e| AppError::Other(format!("OpenLibrary work: {e}")))?;

    // Resolve first author name
    let author = if let Some(authors) = &resp.authors {
        if let Some(first) = authors.first() {
            let auth_url = format!("{}{}.json", BASE, first.author.key);
            match reqwest::get(&auth_url).await {
                Ok(r) => r.json::<OlAuthorResponse>().await.ok().map(|a| a.name),
                Err(_) => None,
            }
        } else {
            None
        }
    } else {
        None
    };

    let cover_url = resp
        .covers
        .and_then(|c| c.into_iter().next())
        .map(|id| format!("https://covers.openlibrary.org/b/id/{}-L.jpg", id));

    Ok(BookData {
        title: resp.title,
        author,
        year: parse_year(resp.first_publish_date.as_deref()),
        description: resp.description.map(|d| d.value),
        subjects: resp.subjects.unwrap_or_default(),
        cover_url,
    })
}
