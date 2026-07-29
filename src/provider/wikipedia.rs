use crate::error::AppError;
use crate::provider::{BookData, GameData, SearchResult};
use reqwest::Client;

const WIKI_BASE: &str = "https://ru.wikipedia.org";
const UA: &str = "shelfie-tui/0.1 (https://github.com/syn7xx/shelfie-tui)";

// ---- Search ----

#[derive(Debug, serde::Deserialize)]
struct WikiSearchResponse {
    query: WikiQuery,
}

#[derive(Debug, serde::Deserialize)]
struct WikiQuery {
    search: Vec<WikiSearchItem>,
}

#[derive(Debug, serde::Deserialize)]
struct WikiSearchItem {
    title: String,
    #[allow(dead_code)]
    pageid: u64,
    snippet: Option<String>,
}

pub async fn search_games(query: &str) -> Result<Vec<SearchResult>, AppError> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let client = Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    // Try title-only first, fall back to full-text for broader searches.
    let items = fetch_search_items(
        &client,
        &format!("intitle:{} incategory:Компьютерные_игры_по_алфавиту", q),
    )
    .await?;
    let results: Vec<_> = items
        .into_iter()
        .filter(|item| title_matches_query(&item.title, q))
        .map(map_to_search_result)
        .collect();
    if !results.is_empty() {
        return Ok(results);
    }
    let items = fetch_search_items(
        &client,
        &format!("{} incategory:Компьютерные_игры_по_алфавиту", q),
    )
    .await?;
    Ok(items.into_iter().map(map_to_search_result).collect())
}

/// Check whether every word of the query appears somewhere in the title.
/// Used to filter intitle results — Wikipedia word-based matching is too loose.
fn title_matches_query(title: &str, query: &str) -> bool {
    let lower_title = title.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|w| lower_title.contains(w))
}

/// Fetch raw Wikipedia search results. Shared by game and book searches.
async fn fetch_search_items(
    client: &Client,
    search_query: &str,
) -> Result<Vec<WikiSearchItem>, AppError> {
    let url = format!(
        "{}/w/api.php?action=query&list=search&srsearch={}&format=json&srlimit=10",
        WIKI_BASE,
        urlencoding::encode(search_query)
    );
    let resp: WikiSearchResponse = client.get(&url).send().await?.json().await?;
    Ok(resp.query.search)
}

fn map_to_search_result(item: WikiSearchItem) -> SearchResult {
    let encoded_title = item.title.replace(' ', "_");
    SearchResult {
        title: item.title,
        year: None,
        url: format!("{}/wiki/{}", WIKI_BASE, encoded_title),
        original_title: None,
        country: None,
    }
}

// ---- Detail ----

pub async fn get_game_details(url: &str) -> Result<GameData, AppError> {
    let client = Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;
    let html = client.get(url).send().await?.text().await?;
    parse_game_page(&html)
}

fn parse_game_page(html: &str) -> Result<GameData, AppError> {
    use scraper::{Html, Selector};

    let doc = Html::parse_document(html);

    // Title from h1 — strip "(игра)" / "(компьютерная игра)" suffix
    let title_sel = Selector::parse("h1#firstHeading").unwrap();
    let raw_title = doc
        .select(&title_sel)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let title = strip_wiki_suffix(&raw_title);

    // Description: first meaningful paragraph. Try multiple selectors for
    // compatibility with different Wikipedia skins.
    let desc_selectors = [
        "div.mw-parser-output > p",
        "div.mw-parser-output p",
        "#mw-content-text p",
    ];
    let mut description = None;
    for sel in &desc_selectors {
        if let Ok(content_sel) = Selector::parse(sel) {
            description = doc
                .select(&content_sel)
                .filter(|p| !p.text().collect::<String>().trim().is_empty())
                .map(|p| p.text().collect::<String>().trim().to_string())
                .next();
            if description.is_some() && description.as_ref().is_some_and(|d| d.len() > 20) {
                break;
            }
            description = None;
        }
    }

    // Infobox
    let infobox_sel = Selector::parse("table.infobox").unwrap();
    let row_sel = Selector::parse("tr").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let img_sel = Selector::parse("img").unwrap();

    let mut developer = None;
    let mut publisher = None;
    let mut year = None;
    let mut cover_url = None;

    if let Some(infobox) = doc.select(&infobox_sel).next() {
        // Cover image — use src (thumbnail is fine for TUI)
        if let Some(img) = infobox.select(&img_sel).next() {
            cover_url = img.value().attr("src").map(resolve_url);
        }

        // Parse rows: <th>key</th> <td>value</td>
        for row in infobox.select(&row_sel) {
            let th_text = row
                .select(&th_sel)
                .next()
                .map(|th| th.text().collect::<String>().trim().to_string());

            let td_text = row
                .select(&td_sel)
                .next()
                .map(|td| td.text().collect::<String>().trim().to_string());

            match th_text.as_deref() {
                Some("Разработчик") | Some("Разработчики") => {
                    developer = td_text;
                }
                Some("Издатель") | Some("Издатели") => {
                    publisher = td_text;
                }
                Some("Дата выпуска") | Some("Дата анонса") | Some("Даты выпуска") =>
                {
                    year = td_text.as_ref().and_then(|t| extract_year(t));
                }
                _ => {}
            }
        }
    }

    Ok(GameData {
        title,
        year,
        description,
        developer,
        publisher,
        cover_url,
    })
}

fn strip_wiki_suffix(title: &str) -> String {
    let trimmed = title.trim();
    // Find the last parenthetical disambiguation group
    if let Some(open) = trimmed.rfind('(') {
        if let Some(close) = trimmed[open..].find(')') {
            let inner = trimmed[open + 1..open + close].trim();
            let is_game_suffix = inner.starts_with("игра")
                || inner.starts_with("компьютерная игра")
                || inner.starts_with("серия игр")
                || inner.starts_with("компьютерные игры");
            if is_game_suffix {
                return trimmed[..open].trim().to_string();
            }
        }
    }
    trimmed.to_string()
}

fn extract_year(text: &str) -> Option<i32> {
    // Find first 4-digit group that looks like a year
    for word in text.split(|c: char| !c.is_ascii_alphanumeric()) {
        if word.len() == 4 && word.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(y) = word.parse::<i32>() {
                if (1950..=2030).contains(&y) {
                    return Some(y);
                }
            }
        }
    }
    None
}

fn resolve_url(src: &str) -> String {
    if src.starts_with("//") {
        format!("https:{src}")
    } else if src.starts_with('/') {
        format!("{WIKI_BASE}{src}")
    } else {
        src.to_string()
    }
}

// ---- Book Search ----

pub async fn search_books(query: &str) -> Result<Vec<SearchResult>, AppError> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(vec![]);
    }
    let client = Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    // Try title-only search first — avoids false positives from full-text matching.
    // Falls back to full-text for author searches (e.g. "чак паланик").
    let items = fetch_search_items(
        &client,
        &format!("intitle:{} incategory:Книги_по_алфавиту", q),
    )
    .await?;
    let results: Vec<_> = items
        .into_iter()
        .filter(|item| !is_person_page(&item.title))
        .filter(|item| title_matches_query(&item.title, q))
        .map(|item| {
            let year = item.snippet.as_deref().and_then(extract_year_from_snippet);
            let mut sr = map_to_search_result(item);
            sr.title = strip_book_suffix(&sr.title);
            sr.year = year;
            sr
        })
        .collect();
    if !results.is_empty() {
        return Ok(results);
    }
    do_wiki_search(&client, &format!("{} incategory:Книги_по_алфавиту", q)).await
}

async fn do_wiki_search(
    client: &Client,
    search_query: &str,
) -> Result<Vec<SearchResult>, AppError> {
    let items = fetch_search_items(client, search_query).await?;
    Ok(items
        .into_iter()
        .filter(|item| !is_person_page(&item.title))
        .map(|item| {
            let year = item.snippet.as_deref().and_then(extract_year_from_snippet);
            let mut sr = map_to_search_result(item);
            sr.title = strip_book_suffix(&sr.title);
            sr.year = year;
            sr
        })
        .collect())
}

/// Wikipedia pages for people use "Фамилия, Имя" format — skip these.
fn is_person_page(title: &str) -> bool {
    title.contains(',')
}

/// Extract first 4-digit year from a Wikipedia snippet.
fn extract_year_from_snippet(snippet: &str) -> Option<String> {
    for word in snippet.split(|c: char| !c.is_ascii_digit()) {
        if word.len() == 4 {
            if let Ok(y) = word.parse::<i32>() {
                if (1500..=2030).contains(&y) {
                    return Some(y.to_string());
                }
            }
        }
    }
    None
}

// ---- Book Detail ----

pub async fn get_book_details(url: &str) -> Result<BookData, AppError> {
    let client = Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;
    let html = client.get(url).send().await?.text().await?;
    parse_book_page(&html)
}

fn parse_book_page(html: &str) -> Result<BookData, AppError> {
    use scraper::{Html, Selector};

    let doc = Html::parse_document(html);

    // Title
    let title_sel = Selector::parse("h1#firstHeading").unwrap();
    let raw_title = doc
        .select(&title_sel)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let title = strip_book_suffix(&raw_title);

    // Description
    let desc_selectors = [
        "div.mw-parser-output > p",
        "div.mw-parser-output p",
        "#mw-content-text p",
    ];
    let mut description = None;
    for sel in &desc_selectors {
        if let Ok(content_sel) = Selector::parse(sel) {
            description = doc
                .select(&content_sel)
                .filter(|p| !p.text().collect::<String>().trim().is_empty())
                .map(|p| p.text().collect::<String>().trim().to_string())
                .next();
            if description.is_some() && description.as_ref().is_some_and(|d| d.len() > 20) {
                break;
            }
            description = None;
        }
    }

    // Infobox
    let infobox_sel = Selector::parse("table.infobox").unwrap();
    let row_sel = Selector::parse("tr").unwrap();
    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();
    let img_sel = Selector::parse("img").unwrap();

    let mut author = None;
    let mut year = None;
    let mut publisher = None;
    let mut genres = None;
    let mut pages: Option<i32> = None;
    let mut isbn = None;
    let mut cover_url = None;

    if let Some(infobox) = doc.select(&infobox_sel).next() {
        if let Some(img) = infobox.select(&img_sel).next() {
            cover_url = img.value().attr("src").map(resolve_url);
        }

        for row in infobox.select(&row_sel) {
            let th_text = row
                .select(&th_sel)
                .next()
                .map(|th| th.text().collect::<String>().trim().to_string());

            let td_text = row
                .select(&td_sel)
                .next()
                .map(|td| td.text().collect::<String>().trim().to_string());

            match th_text.as_deref() {
                Some("Автор") | Some("Авторы") => {
                    author = td_text;
                }
                Some("Жанр") | Some("Жанры") => {
                    genres = td_text;
                }
                Some("Год написания")
                | Some("Дата первой публикации")
                | Some("Дата публикации")
                | Some("Год издания")
                | Some("Год")
                | Some("Дата написания") => {
                    year = td_text.as_ref().and_then(|t| extract_year(t));
                }
                Some("Издательство") | Some("Издатель") => {
                    publisher = td_text;
                }
                Some("Количество страниц") | Some("Страниц") => {
                    pages = td_text
                        .and_then(|t| t.split_whitespace().next().and_then(|n| n.parse().ok()));
                }
                Some("ISBN") => {
                    isbn = td_text;
                }
                _ => {}
            }
        }
    }

    let subjects = genres
        .map(|g| g.split(',').map(|s| s.trim().to_string()).collect())
        .unwrap_or_default();

    Ok(BookData {
        title,
        author,
        year,
        description,
        subjects,
        publisher,
        pages,
        isbn,
        cover_url,
    })
}

fn strip_book_suffix(title: &str) -> String {
    let trimmed = title.trim();
    if let Some(open) = trimmed.rfind('(') {
        if let Some(close) = trimmed[open..].find(')') {
            let inner = trimmed[open + 1..open + close].trim();
            let is_book_suffix = inner.starts_with("роман")
                || inner == "книга"
                || inner.starts_with("повесть")
                || inner.starts_with("рассказ")
                || inner.starts_with("сборник")
                || inner.starts_with("графический роман");
            if is_book_suffix {
                return trimmed[..open].trim().to_string();
            }
        }
    }
    trimmed.to_string()
}
