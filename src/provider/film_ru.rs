use crate::error::AppError;
use crate::provider::{MovieData, SearchResult};
use reqwest::Client;
use scraper::{Html, Selector};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
                         (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36";

const BASE_URL: &str = "https://www.film.ru";

pub async fn search(query: &str) -> Result<Vec<SearchResult>, AppError> {
    let client = Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    let encoded = query.replace(' ', "+");
    let url = format!("{}/search?text={}", BASE_URL, encoded);

    let resp = client.get(&url).send().await?;
    let body = resp.text().await?;
    let doc = Html::parse_document(&body);

    let link_selectors = [
        "a.movie_link",
        ".film_list a.film_link",
        ".movies_list a",
        ".search-results a[href]",
        ".block_movies_list a",
        "a[href*=\"/movies/\"]",
        "a[href*=\"/film/\"]",
    ];

    let mut results: Vec<SearchResult> = Vec::new();
    let mut seen_urls = std::collections::HashSet::new();

    for sel_str in &link_selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            for el in doc.select(&sel) {
                let href = el.value().attr("href").unwrap_or("");
                if href.is_empty() {
                    continue;
                }
                let full_url = if href.starts_with("http") {
                    href.to_string()
                } else if href.starts_with('/') {
                    format!("{}{}", BASE_URL, href)
                } else {
                    format!("{}/{}", BASE_URL, href)
                };

                if seen_urls.contains(&full_url) {
                    continue;
                }

                let title = el.text().collect::<Vec<_>>().join("").trim().to_string();

                if title.is_empty() || title.len() < 2 {
                    continue;
                }

                let year = extract_year_from_text(&title);

                seen_urls.insert(full_url.clone());
                results.push(SearchResult {
                    title: clean_title(title),
                    year,
                    url: full_url,
                });
            }
        }
    }

    if results.is_empty() {
        return Err(AppError::Parse("No search results found".into()));
    }

    Ok(results)
}

pub async fn get_details(url: &str) -> Result<MovieData, AppError> {
    let client = Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    let resp = client.get(url).send().await?;
    let body = resp.text().await?;
    let doc = Html::parse_document(&body);

    let title = parse_title(&doc);
    let original_title = parse_original_title(&doc);
    let year = parse_year(&doc, &title);
    let description = parse_description(&doc);
    let runtime_min = parse_runtime(&doc);
    let countries = parse_countries(&doc);
    let genres = parse_genres(&doc);

    if title.is_empty() {
        return Err(AppError::Parse("Could not extract movie title".into()));
    }

    Ok(MovieData {
        title,
        original_title,
        year,
        description,
        runtime_min,
        countries,
        genres,
    })
}

fn parse_title(doc: &Html) -> String {
    // Try og:title meta first
    if let Ok(sel) = Selector::parse("meta[property=\"og:title\"]") {
        if let Some(el) = doc.select(&sel).next() {
            if let Some(content) = el.value().attr("content") {
                let t = content.trim();
                if !t.is_empty() {
                    return clean_title(t.to_string());
                }
            }
        }
    }

    // Try og:title with name attribute
    if let Ok(sel) = Selector::parse("meta[name=\"og:title\"]") {
        if let Some(el) = doc.select(&sel).next() {
            if let Some(content) = el.value().attr("content") {
                let t = content.trim();
                if !t.is_empty() {
                    return clean_title(t.to_string());
                }
            }
        }
    }

    // Try h1
    for h1_sel in &[
        "h1",
        "h1[itemprop=\"name\"]",
        ".movie_title h1",
        ".film-title h1",
    ] {
        if let Ok(sel) = Selector::parse(h1_sel) {
            if let Some(el) = doc.select(&sel).next() {
                let t: String = el.text().collect::<Vec<_>>().join("").trim().to_string();
                if !t.is_empty() {
                    return clean_title(t);
                }
            }
        }
    }

    // Last resort: <title> tag
    if let Ok(sel) = Selector::parse("title") {
        if let Some(el) = doc.select(&sel).next() {
            let t: String = el.text().collect::<Vec<_>>().join("").trim().to_string();
            // Strip site suffix like " — Film.ru" or " | Film.ru"
            let cleaned = t
                .split(" — ")
                .next()
                .unwrap_or(&t)
                .split(" | ")
                .next()
                .unwrap_or(&t)
                .split(" - ")
                .next()
                .unwrap_or(&t)
                .to_string();
            if !cleaned.is_empty() {
                return clean_title(cleaned);
            }
        }
    }

    String::new()
}

fn parse_original_title(doc: &Html) -> Option<String> {
    let selectors = [
        ".original-title",
        ".original_title",
        ".movie-original-title",
        "[itemprop=\"alternateName\"]",
        ".alt-title",
    ];

    for sel_str in &selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            if let Some(el) = doc.select(&sel).next() {
                let t: String = el.text().collect::<Vec<_>>().join("").trim().to_string();
                if !t.is_empty() && t.len() > 1 {
                    return Some(t);
                }
            }
        }
    }

    None
}

fn parse_year(doc: &Html, title: &str) -> Option<i32> {
    // Try extracting from title first (e.g. "Movie Name (2023)")
    if let Some(y) = extract_year_from_text(title) {
        return Some(y);
    }

    // Try meta tags
    if let Ok(sel) = Selector::parse("meta[property=\"og:title\"]") {
        if let Some(el) = doc.select(&sel).next() {
            if let Some(content) = el.value().attr("content") {
                if let Some(y) = extract_year_from_text(content) {
                    return Some(y);
                }
            }
        }
    }

    // Try year-specific elements
    let year_selectors = [
        ".movie-year",
        ".film-year",
        ".year",
        "[itemprop=\"dateCreated\"]",
        "span.year",
        ".release-year",
    ];

    for sel_str in &year_selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            if let Some(el) = doc.select(&sel).next() {
                let t: String = el.text().collect::<Vec<_>>().join("").trim().to_string();
                if let Some(y) = extract_year_from_text(&t) {
                    return Some(y);
                }
            }
        }
    }

    // Try to find year in definition lists
    if let Ok(sel) = Selector::parse("dt, .param-label, .info-label") {
        for dt in doc.select(&sel) {
            let label: String = dt.text().collect::<Vec<_>>().join("").trim().to_lowercase();
            if label.contains("год") {
                // Next sibling or following element
                let dd_sel = Selector::parse("dd, .param-value, .info-value, span").ok();
                if let Some(dd_sel) = dd_sel {
                    let mut iter = doc.select(&dd_sel);
                    if let Some(dd) = iter.next() {
                        let t: String = dd.text().collect::<Vec<_>>().join("").trim().to_string();
                        if let Some(y) = extract_year_from_text(&t) {
                            return Some(y);
                        }
                    }
                }
                // Try next sibling text
                if let Some(next) = dt.next_sibling() {
                    if let Some(tn) = next.value().as_text() {
                        if let Some(y) = extract_year_from_text(tn.trim()) {
                            return Some(y);
                        }
                    }
                }
            }
        }
    }

    None
}

fn parse_description(doc: &Html) -> Option<String> {
    // og:description meta
    if let Ok(sel) = Selector::parse("meta[property=\"og:description\"]") {
        if let Some(el) = doc.select(&sel).next() {
            if let Some(content) = el.value().attr("content") {
                let d = content.trim().to_string();
                if !d.is_empty() {
                    return Some(d);
                }
            }
        }
    }

    // meta description
    if let Ok(sel) = Selector::parse("meta[name=\"description\"]") {
        if let Some(el) = doc.select(&sel).next() {
            if let Some(content) = el.value().attr("content") {
                let d = content.trim().to_string();
                if !d.is_empty() {
                    return Some(d);
                }
            }
        }
    }

    // Description block
    let desc_selectors = [
        ".movie-description",
        ".film-description",
        ".synopsis",
        "[itemprop=\"description\"]",
        ".description",
        ".film-synopsis",
        ".movie-synopsis",
    ];

    for sel_str in &desc_selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            if let Some(el) = doc.select(&sel).next() {
                let d: String = el.text().collect::<Vec<_>>().join(" ").trim().to_string();
                // Collapse multiple spaces
                let d = d.split_whitespace().collect::<Vec<_>>().join(" ");
                if !d.is_empty() && d.len() > 20 {
                    return Some(d);
                }
            }
        }
    }

    None
}

fn parse_runtime(doc: &Html) -> Option<i32> {
    // Look for text containing "мин" (Russian for "min")
    let runtime_selectors = [
        ".movie-runtime",
        ".film-runtime",
        ".runtime",
        "[itemprop=\"duration\"]",
    ];

    for sel_str in &runtime_selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            if let Some(el) = doc.select(&sel).next() {
                let t: String = el.text().collect::<Vec<_>>().join("").trim().to_string();
                if let Some(mins) = parse_runtime_text(&t) {
                    return Some(mins);
                }
            }
        }
    }

    // Try definition list for "Время" or "Продолжительность"
    if let Ok(sel) = Selector::parse("dt, .param-label, .info-label, th") {
        for dt in doc.select(&sel) {
            let label: String = dt.text().collect::<Vec<_>>().join("").trim().to_lowercase();
            if label.contains("время")
                || label.contains("продолжительность")
                || label.contains("хронометраж")
            {
                if let Ok(dd_sel) = Selector::parse("dd, .param-value, .info-value, td, span") {
                    if let Some(dd) = doc.select(&dd_sel).next() {
                        let t: String = dd.text().collect::<Vec<_>>().join("").trim().to_string();
                        if let Some(mins) = parse_runtime_text(&t) {
                            return Some(mins);
                        }
                    }
                }
                if let Some(next) = dt.next_sibling() {
                    if let Some(tn) = next.value().as_text() {
                        if let Some(mins) = parse_runtime_text(tn.trim()) {
                            return Some(mins);
                        }
                    }
                }
            }
        }
    }

    // Search entire body text for runtime pattern as last resort
    if let Ok(sel) = Selector::parse("body") {
        if let Some(body) = doc.select(&sel).next() {
            let full_text: String = body.text().collect::<Vec<_>>().join(" ");
            if let Some(mins) = parse_runtime_text(&full_text) {
                return Some(mins);
            }
        }
    }

    None
}

fn parse_countries(doc: &Html) -> Vec<String> {
    // Try meta
    if let Ok(sel) = Selector::parse("meta[itemprop=\"countryOfOrigin\"]") {
        if let Some(el) = doc.select(&sel).next() {
            if let Some(content) = el.value().attr("content") {
                return split_and_clean(content);
            }
        }
    }

    // Try definition list
    if let Ok(sel) = Selector::parse("dt, .param-label, .info-label, th") {
        for dt in doc.select(&sel) {
            let label: String = dt.text().collect::<Vec<_>>().join("").trim().to_lowercase();
            if label.contains("страна") || label.contains("производство") {
                if let Ok(dd_sel) = Selector::parse("dd, .param-value, .info-value, td, span, a") {
                    let mut parts = Vec::new();
                    for dd in doc.select(&dd_sel) {
                        let t: String = dd.text().collect::<Vec<_>>().join("").trim().to_string();
                        if !t.is_empty() {
                            parts.push(t);
                        }
                    }
                    if !parts.is_empty() {
                        return parts;
                    }
                }
                if let Some(next) = dt.next_sibling() {
                    if let Some(tn) = next.value().as_text() {
                        let t = tn.trim().to_string();
                        if !t.is_empty() {
                            return split_and_clean(&t);
                        }
                    }
                }
            }
        }
    }

    Vec::new()
}

fn parse_genres(doc: &Html) -> Vec<String> {
    // Try meta
    for meta_sel in &[
        "meta[property=\"og:video:tag\"]",
        "meta[itemprop=\"genre\"]",
        "meta[name=\"genre\"]",
    ] {
        if let Ok(sel) = Selector::parse(meta_sel) {
            for el in doc.select(&sel) {
                if let Some(content) = el.value().attr("content") {
                    let t = content.trim().to_string();
                    if !t.is_empty() && t.len() > 1 {
                        return split_and_clean(&t);
                    }
                }
            }
        }
    }

    // Try genre links/spans
    let genre_selectors = [
        ".movie-genres a",
        ".film-genres a",
        ".genres a",
        ".genre-list a",
        "a[href*=\"/genre/\"]",
        "a[href*=\"/genres/\"]",
        ".genre-item",
        "[itemprop=\"genre\"]",
    ];

    for sel_str in &genre_selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            let genres: Vec<String> = doc
                .select(&sel)
                .filter_map(|el| {
                    let t: String = el.text().collect::<Vec<_>>().join("").trim().to_string();
                    if t.is_empty() || t.len() < 2 {
                        None
                    } else {
                        Some(t)
                    }
                })
                .collect();
            if !genres.is_empty() {
                return genres;
            }
        }
    }

    // Try definition list for "Жанр"
    if let Ok(sel) = Selector::parse("dt, .param-label, .info-label, th") {
        for dt in doc.select(&sel) {
            let label: String = dt.text().collect::<Vec<_>>().join("").trim().to_lowercase();
            if label.contains("жанр") {
                if let Ok(dd_sel) = Selector::parse("dd, .param-value, .info-value, td, span, a") {
                    let mut genres = Vec::new();
                    for dd in doc.select(&dd_sel) {
                        let t: String = dd.text().collect::<Vec<_>>().join("").trim().to_string();
                        if !t.is_empty() && t.len() > 1 {
                            genres.push(t);
                        }
                    }
                    if !genres.is_empty() {
                        return genres;
                    }
                }
                if let Some(next) = dt.next_sibling() {
                    if let Some(tn) = next.value().as_text() {
                        let t = tn.trim().to_string();
                        if !t.is_empty() {
                            return split_and_clean(&t);
                        }
                    }
                }
            }
        }
    }

    Vec::new()
}

// --- Helpers ---

fn extract_year_from_text(text: &str) -> Option<i32> {
    // Try "(YYYY)" pattern
    if let Some(start) = text.rfind('(') {
        if let Some(end) = text[start..].find(')') {
            let candidate = &text[start + 1..start + end];
            if candidate.len() == 4 {
                if let Ok(year) = candidate.parse::<i32>() {
                    if year >= 1895 && year <= 2100 {
                        return Some(year);
                    }
                }
            }
        }
    }

    // Try bare 4-digit year
    for word in text.split_whitespace() {
        let w = word.trim_matches(|c: char| !c.is_ascii_digit());
        if w.len() == 4 {
            if let Ok(year) = w.parse::<i32>() {
                if year >= 1895 && year <= 2100 {
                    return Some(year);
                }
            }
        }
    }

    None
}

fn parse_runtime_text(text: &str) -> Option<i32> {
    let text = text.to_lowercase();

    // Pattern: "120 мин" or "120 мин." or "120 мин. / 02:00:00" etc.
    for word in text.split_whitespace() {
        let cleaned = word.trim_matches(|c: char| !c.is_ascii_digit());
        if let Ok(n) = cleaned.parse::<i32>() {
            if n > 0 && n < 1500 {
                return Some(n);
            }
        }
    }

    // Try "чч:мм:сс" format
    for word in text.split_whitespace() {
        let parts: Vec<&str> = word.split(':').collect();
        if parts.len() == 2 {
            if let (Ok(h), Ok(m)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>()) {
                return Some(h * 60 + m);
            }
        } else if parts.len() == 3 {
            if let (Ok(h), Ok(m)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>()) {
                return Some(h * 60 + m);
            }
        }
    }

    None
}

fn clean_title(title: String) -> String {
    // Strip year suffix like " (2023)" from the title
    let mut t = title.trim().to_string();

    // Remove trailing year in parentheses
    if let Some(pos) = t.rfind('(') {
        let rest = &t[pos..];
        if rest.len() >= 6 && rest.len() <= 8 && rest.ends_with(')') {
            let inner = &rest[1..rest.len() - 1];
            if inner.len() == 4 && inner.parse::<i32>().is_ok() {
                t = t[..pos].trim_end().to_string();
            }
        }
    }

    // Collapse whitespace
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_and_clean(text: &str) -> Vec<String> {
    text.split(',')
        .flat_map(|s| s.split('/'))
        .flat_map(|s| s.split(';'))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.len() > 1)
        .collect()
}
