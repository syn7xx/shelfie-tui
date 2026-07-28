use crate::error::AppError;
use crate::provider::{CdData, SearchResult};
use serde_json::Value;

const API_BASE: &str = "https://api.deezer.com";

pub async fn search_albums(query: &str) -> Result<Vec<SearchResult>, AppError> {
    let url = format!("{}/search/album?q={}", API_BASE, query);
    let body = reqwest::get(&url).await?.text().await?;
    let resp: Value = serde_json::from_str(&body).map_err(|e| AppError::Parse(e.to_string()))?;

    let data = match resp.get("data").and_then(|d| d.as_array()) {
        Some(arr) => arr,
        None => return Ok(Vec::new()),
    };

    let results: Vec<SearchResult> = data
        .iter()
        .filter_map(|album| {
            let id = album.get("id").and_then(|v| v.as_i64())?;
            let title = album
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown")
                .to_string();
            // Deezer search API lacks release_date; show record_type instead
            let year = album
                .get("record_type")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let url = format!("{}/album/{}", API_BASE, id);

            Some(SearchResult {
                title,
                year,
                url,
                original_title: None,
                country: None,
            })
        })
        .collect();

    Ok(results)
}

pub async fn get_album_details(album_id: i64) -> Result<CdData, AppError> {
    let url = format!("{}/album/{}", API_BASE, album_id);
    let body = reqwest::get(&url).await?.text().await?;
    let album: Value = serde_json::from_str(&body).map_err(|e| AppError::Parse(e.to_string()))?;

    let title = album
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_string();

    let artist = album
        .get("artist")
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let year = album
        .get("release_date")
        .and_then(|v| v.as_str())
        .and_then(|d| d.chars().take(4).collect::<String>().parse::<i32>().ok());

    let album_type = album
        .get("record_type")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let label = album
        .get("label")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let genres: Vec<String> = album
        .get("genres")
        .and_then(|g| g.get("data"))
        .and_then(|d| d.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|g| {
                    g.get("name")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string())
                })
                .collect()
        })
        .unwrap_or_default();

    let deezer_id = Some(album_id);

    let track_count = album
        .get("nb_tracks")
        .and_then(|v| v.as_i64())
        .map(|n| n as i32);

    let cover_url = album
        .get("cover_xl")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            album
                .get("cover_big")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        });

    Ok(CdData {
        title,
        artist,
        year,
        album_type,
        label,
        genres,
        deezer_id,
        track_count,
        cover_url,
    })
}
