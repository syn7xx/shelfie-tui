use shelfie_tui::backup::{Backup, BackupItem, Details};
use shelfie_tui::db::models::MovieDetails;

#[test]
fn backup_serde_roundtrip() {
    let backup = Backup {
        version: 1,
        exported_at: "2026-08-26T00:00:00Z".into(),
        items: vec![BackupItem {
            id: "abc".into(),
            item_type: "movie".into(),
            title: "Fight Club".into(),
            original_title: None,
            year: Some(1999),
            description: Some("desc".into()),
            created_at: "2026-08-26 00:00:00".into(),
            updated_at: "2026-08-26 00:00:00".into(),
            user: None,
            details: Details::Movie(MovieDetails {
                item_id: "abc".into(),
                runtime_min: Some(139),
                countries: Some("US".into()),
                genres: Some("Drama".into()),
                edition_type: Some("Blu-ray".into()),
                director: Some("Fincher".into()),
            }),
            cover_base64: Some("aGVsbG8=".into()),
        }],
    };

    let raw = serde_json::to_string_pretty(&backup).unwrap();
    let parsed: Backup = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed.version, 1);
    assert_eq!(parsed.items.len(), 1);
    assert_eq!(parsed.items[0].title, "Fight Club");
    assert_eq!(parsed.items[0].cover_base64.as_deref(), Some("aGVsbG8="));
    match &parsed.items[0].details {
        Details::Movie(d) => assert_eq!(d.runtime_min, Some(139)),
        _ => panic!("expected movie details"),
    }
}

use shelfie_tui::backup::export_json;
use shelfie_tui::db;

#[tokio::test]
async fn export_writes_valid_json_with_cover() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("test.db");
    let db_path_str = db_path.to_string_lossy().to_string();
    let pool = db::init(&db_path_str).await.unwrap();

    let item = db::queries::create_movie(
        &pool,
        "Fight Club",
        None,
        Some(1999),
        Some("desc"),
        &shelfie_tui::db::models::MovieDetails {
            item_id: String::new(),
            runtime_min: Some(139),
            countries: Some("US".into()),
            genres: Some("Drama".into()),
            edition_type: Some("Blu-ray".into()),
            director: Some("Fincher".into()),
        },
    )
    .await
    .unwrap();
    db::queries::save_cover(&pool, &item.id, b"fakeimagebytes")
        .await
        .unwrap();

    let out = dir.path().join("backup.json");
    let out_str = out.to_string_lossy().to_string();

    let count = export_json(&pool, &out_str).await.unwrap();
    assert_eq!(count, 1);

    let raw = std::fs::read_to_string(&out_str).unwrap();
    let parsed: shelfie_tui::backup::Backup = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed.version, 1);
    assert_eq!(parsed.items.len(), 1);
    assert_eq!(parsed.items[0].title, "Fight Club");
    assert_eq!(
        parsed.items[0].cover_base64.as_deref(),
        Some("ZmFrZWltYWdlYnl0ZXM=")
    );
}

use shelfie_tui::backup::{ImportMode, import_json};

#[tokio::test]
async fn import_merge_skips_existing_ids() {
    let src_dir = tempfile::tempdir().unwrap();
    let src_path = src_dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();
    let item = db::queries::create_book(
        &src,
        "Project Hail Mary",
        None,
        Some(2021),
        None,
        &shelfie_tui::db::models::BookDetails {
            item_id: String::new(),
            author: Some("Andy Weir".into()),
            pages: Some(476),
            publisher: None,
            isbn: None,
            genres: None,
        },
    )
    .await
    .unwrap();
    db::queries::save_cover(&src, &item.id, b"coverbytes")
        .await
        .unwrap();
    let file = src_dir.path().join("backup.json");
    let file_str = file.to_string_lossy().to_string();
    export_json(&src, &file_str).await.unwrap();

    let dst_dir = tempfile::tempdir().unwrap();
    let dst_path = dst_dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();

    // First import: nothing exists -> all imported.
    let s1 = import_json(&dst, &file_str, ImportMode::Merge)
        .await
        .unwrap();
    assert_eq!(s1.imported, 1);
    assert_eq!(s1.skipped, 0);

    // Second import: same ids -> all skipped, data unchanged.
    let s2 = import_json(&dst, &file_str, ImportMode::Merge)
        .await
        .unwrap();
    assert_eq!(s2.imported, 0);
    assert_eq!(s2.skipped, 1);

    let items = db::queries::list_items(&dst, Some("book"), None, None)
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
    let cover = db::queries::get_cover(&dst, &item.id).await.unwrap();
    assert_eq!(cover.as_deref(), Some(&b"coverbytes"[..]));
}

#[tokio::test]
async fn import_replace_clears_existing() {
    let src_dir = tempfile::tempdir().unwrap();
    let src_path = src_dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();
    db::queries::create_movie(
        &src,
        "New Movie",
        None,
        Some(2020),
        None,
        &shelfie_tui::db::models::MovieDetails {
            item_id: String::new(),
            runtime_min: None,
            countries: None,
            genres: None,
            edition_type: None,
            director: None,
        },
    )
    .await
    .unwrap();
    let file = src_dir.path().join("backup.json");
    let file_str = file.to_string_lossy().to_string();
    export_json(&src, &file_str).await.unwrap();

    let dst_dir = tempfile::tempdir().unwrap();
    let dst_path = dst_dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();
    // Pre-existing unrelated item that should be wiped.
    db::queries::create_cd(
        &dst,
        "Old CD",
        None,
        Some(1990),
        None,
        &shelfie_tui::db::models::CdDetails {
            item_id: String::new(),
            artist: None,
            album_type: None,
            label: None,
            catalog_number: None,
            cd_format: None,
            disc_count: None,
            genres: None,
            countries: None,
            deezer_id: None,
            rating: None,
            comment: None,
        },
    )
    .await
    .unwrap();

    let s = import_json(&dst, &file_str, ImportMode::Replace)
        .await
        .unwrap();
    assert_eq!(s.imported, 1);
    assert_eq!(s.skipped, 0);

    let movies = db::queries::list_items(&dst, Some("movie"), None, None)
        .await
        .unwrap();
    let cds = db::queries::list_items(&dst, Some("cd"), None, None)
        .await
        .unwrap();
    assert_eq!(movies.len(), 1);
    assert_eq!(movies[0].item.title, "New Movie");
    assert_eq!(cds.len(), 0);
}
