use crate::error::AppError;
use crate::provider::{MovieData, SearchResult};
use reqwest::Client;
use serde::Deserialize;

const BASE_URL: &str = "https://www.film.ru";
const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124 Safari/537.36";

// ---- Search ----

pub async fn search(query: &str) -> Result<Vec<SearchResult>, AppError> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let client = Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;
    let url = format!(
        "{}/search/result?text={}&type=movies",
        BASE_URL,
        urlencoding::encode(q)
    );
    let html = client.get(&url).send().await?.text().await?;
    Ok(parse_search_html(&html))
}

fn parse_search_html(html: &str) -> Vec<SearchResult> {
    use scraper::{Html, Selector};

    let doc = Html::parse_document(html);
    let link_sel = Selector::parse("div#movies_list a[href]").unwrap();
    let strong_sel = Selector::parse("strong").unwrap();
    let span_sel = Selector::parse("span").unwrap();

    doc.select(&link_sel)
        .filter_map(|a| {
            let href = a.value().attr("href")?;
            let slug = href.strip_prefix("/movies/")?;

            let title = a
                .value()
                .attr("title")
                .map(|t| t.trim_end_matches('.').trim().to_string())
                .or_else(|| {
                    // Название из атрибута title всегда точнее, strong — запасной
                    a.select(&strong_sel)
                        .next()
                        .map(|el| el.text().collect::<String>().trim().to_string())
                })?;

            let spans: Vec<String> = a
                .select(&span_sel)
                .map(|s| s.text().collect::<String>().trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            // Find the span with year info (e.g. "1999, драма, США")
            let year_span_idx = spans.iter().position(|s| {
                s.chars().next().is_some_and(|c| c.is_ascii_digit())
                    && s.split(',').next().is_some_and(|part| {
                        part.trim().len() == 4 && part.trim().chars().all(|c| c.is_ascii_digit())
                    })
            });

            let year = year_span_idx
                .and_then(|idx| spans[idx].split(',').next())
                .map(|y| y.trim().to_string());

            // Original title: the span right before the year span
            let original_title = year_span_idx.and_then(|idx| {
                if idx > 0 {
                    Some(spans[idx - 1].clone())
                } else {
                    None
                }
            });

            // Country: last comma-separated part of the year span
            let country = year_span_idx
                .and_then(|idx| spans[idx].split(',').next_back())
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty());

            Some(SearchResult {
                title,
                year,
                url: format!("{}/movies/{}", BASE_URL, slug),
                original_title,
                country,
            })
        })
        .collect()
}

// ---- Detail (JSON-LD) ----

#[derive(Debug, Deserialize)]
struct LdMovie {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, rename = "alternateName")]
    alternate_name: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    genre: Option<serde_json::Value>,
    #[serde(default)]
    duration: Option<String>,
    #[serde(default, rename = "dateCreated")]
    date_created: Option<serde_json::Value>,
    #[serde(default, rename = "countryOfOrigin")]
    country_of_origin: Option<serde_json::Value>,
    #[serde(default)]
    director: Option<serde_json::Value>,
}

pub async fn get_details(url: &str) -> Result<MovieData, AppError> {
    let client = Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;
    let html = client.get(url).send().await?.text().await?;
    parse_movie_page(&html, url)
}

fn next_char_boundary(s: &str, idx: usize) -> usize {
    if idx >= s.len() || s.is_char_boundary(idx) {
        return idx;
    }
    let mut i = idx;
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

fn parse_movie_page(html: &str, _url: &str) -> Result<MovieData, AppError> {
    let ld = extract_jsonld_movie(html)?;

    let title = ld.name.as_deref().unwrap_or("Unknown").trim().to_string();
    let original_title = ld
        .alternate_name
        .clone()
        .filter(|a| !a.trim().is_empty() && a.trim().to_lowercase() != title.to_lowercase());
    let year = ld.date_created.as_ref().and_then(extract_year_from_ld);

    let description = ld.description.filter(|d| !d.trim().is_empty());

    let runtime_min = ld.duration.as_deref().and_then(parse_iso_duration);

    let genres = ld
        .genre
        .as_ref()
        .and_then(flatten_genres)
        .unwrap_or_default();
    let countries = ld
        .country_of_origin
        .as_ref()
        .and_then(|v| match v {
            serde_json::Value::Array(a) => Some(
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();

    let director = ld.director.as_ref().and_then(extract_director_from_ld);

    // JSON-LD image first, then fallback to HTML poster
    let cover_url = extract_image_from_html(html);

    Ok(MovieData {
        title,
        original_title,
        year,
        description,
        runtime_min,
        countries,
        genres,
        director,
        cover_url,
    })
}

fn extract_jsonld_movie(html: &str) -> Result<LdMovie, AppError> {
    let needle = "application/ld+json";
    let mut pos = 0usize;

    while let Some(rel) = html[pos..].find("<script") {
        let abs = pos + rel;
        let tail = html.get(abs..).unwrap_or("");
        let Some(gt) = tail.find('>') else {
            break;
        };
        if !tail[..=gt].to_ascii_lowercase().contains(needle) {
            pos = next_char_boundary(html, abs + 1);
            continue;
        }
        let json_start = abs + gt + 1;
        let body = html.get(json_start..).unwrap_or("");
        let end = find_closing_script(body)?;
        let raw = body[..end].trim();
        pos = next_char_boundary(html, json_start + end + 9);

        let v: serde_json::Value = match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for node in collect_ld_nodes(&v) {
            if !is_movie_type(&node) {
                continue;
            }
            if let Ok(m) = serde_json::from_value::<LdMovie>(node) {
                if m.name.as_ref().is_some_and(|s| !s.trim().is_empty()) {
                    return Ok(m);
                }
            }
        }
    }
    Err(AppError::Parse("No movie JSON-LD found".into()))
}

fn find_closing_script(body: &str) -> Result<usize, AppError> {
    let pat = b"</script>";
    let b = body.as_bytes();
    for i in 0..=b.len().saturating_sub(pat.len()) {
        if b[i..i + pat.len()]
            .iter()
            .zip(pat)
            .all(|(a, p)| a.to_ascii_lowercase() == *p)
        {
            return Ok(i);
        }
    }
    Err(AppError::Parse("Unclosed script tag".into()))
}

fn collect_ld_nodes(v: &serde_json::Value) -> Vec<serde_json::Value> {
    match v {
        serde_json::Value::Array(arr) => arr.clone(),
        serde_json::Value::Object(m) if m.contains_key("@graph") => m
            .get("@graph")
            .and_then(|g| g.as_array())
            .cloned()
            .unwrap_or_default(),
        _ => vec![v.clone()],
    }
}

fn is_movie_type(v: &serde_json::Value) -> bool {
    match v.get("@type") {
        Some(serde_json::Value::String(s)) => s.eq_ignore_ascii_case("movie"),
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .any(|x| x.as_str().is_some_and(|s| s.eq_ignore_ascii_case("movie"))),
        _ => false,
    }
}

fn flatten_genres(v: &serde_json::Value) -> Option<Vec<String>> {
    match v {
        serde_json::Value::String(s) => Some(
            s.split(',')
                .map(|g| g.trim().to_string())
                .filter(|g| !g.is_empty())
                .collect(),
        ),
        serde_json::Value::Array(a) => {
            let parts: Vec<String> = a
                .iter()
                .filter_map(|x| {
                    x.as_str()
                        .or_else(|| x.get("name").and_then(|n| n.as_str()))
                })
                .map(String::from)
                .collect();
            if parts.is_empty() { None } else { Some(parts) }
        }
        _ => None,
    }
}

fn parse_iso_duration(dur: &str) -> Option<i32> {
    let s = dur.strip_prefix("PT")?;
    let mut total = 0i32;
    let mut rest = s;
    if let Some(h) = rest.find('H') {
        total += rest[..h].parse::<i32>().ok()? * 60;
        rest = &rest[h + 1..];
    }
    if let Some(m) = rest.find('M') {
        total += rest[..m].parse::<i32>().ok()?;
    }
    if total > 0 { Some(total) } else { None }
}

fn extract_year_from_ld(v: &serde_json::Value) -> Option<i32> {
    match v {
        serde_json::Value::Number(n) => n.as_i64().map(|y| y as i32),
        serde_json::Value::String(s) => s.chars().take(4).collect::<String>().parse::<i32>().ok(),
        _ => None,
    }
}

fn extract_director_from_ld(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Array(arr) => arr
            .first()
            .and_then(|d| d.get("name"))
            .and_then(|n| n.as_str())
            .map(String::from),
        _ => None,
    }
}

fn extract_image_from_html(html: &str) -> Option<String> {
    use scraper::{Html, Selector};

    let doc = Html::parse_document(html);
    let sel = Selector::parse(".wrapper_movies_poster img").ok()?;

    for img in doc.select(&sel) {
        let src = img
            .value()
            .attr("data-src")
            .or_else(|| img.value().attr("src"))?;

        if src.is_empty() {
            continue;
        }

        let url = if src.starts_with('/') {
            format!("{}{}", BASE_URL, src)
        } else if src.starts_with("http") {
            src.to_string()
        } else {
            format!("{}/{}", BASE_URL, src)
        };

        return Some(url);
    }

    None
}
