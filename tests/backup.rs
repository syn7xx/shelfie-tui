use shelfie_tui::backup::{Backup, BackupItem, Details, ImportMode, export_json, import_json};
use shelfie_tui::db;
use shelfie_tui::db::models::{BookDetails, CdDetails, GameDetails, MovieDetails};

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

#[tokio::test]
async fn import_invalid_json_errors_and_leaves_db_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.json");
    let bad_str = bad.to_string_lossy().to_string();
    std::fs::write(&bad_str, "not json").unwrap();

    let dst_path = dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();

    let res = import_json(&dst, &bad_str, ImportMode::Merge).await;
    assert!(res.is_err(), "invalid JSON must fail the import");

    let items = db::queries::list_items(&dst, None, None, None)
        .await
        .unwrap();
    assert!(items.is_empty(), "failed import must not touch the DB");
}

#[tokio::test]
async fn import_rolls_back_on_bad_cover() {
    // Build a 2-item backup file whose SECOND item has an invalid cover_base64.
    // export_json orders by title, so "A Movie" lands at items[0] (valid) and
    // "B Movie" at items[1] (to be corrupted).
    let src_dir = tempfile::tempdir().unwrap();
    let src_path = src_dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();
    for title in ["A Movie", "B Movie"] {
        let item = db::queries::create_movie(
            &src,
            title,
            None,
            Some(2020),
            None,
            &shelfie_tui::db::models::MovieDetails {
                item_id: String::new(),
                runtime_min: Some(100),
                countries: None,
                genres: None,
                edition_type: None,
                director: None,
            },
        )
        .await
        .unwrap();
        db::queries::save_cover(&src, &item.id, b"coverbytes")
            .await
            .unwrap();
    }
    let good_file = src_dir.path().join("good.json");
    let good_file_str = good_file.to_string_lossy().to_string();
    export_json(&src, &good_file_str).await.unwrap();

    // Corrupt items[1].cover_base64 via serde_json::Value, re-serialize to a file.
    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&good_file_str).unwrap()).unwrap();
    value["items"][1]["cover_base64"] = serde_json::Value::String("!!!not-base64!!!".into());
    let bad_file = src_dir.path().join("bad.json");
    let bad_file_str = bad_file.to_string_lossy().to_string();
    std::fs::write(&bad_file_str, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    let dst_dir = tempfile::tempdir().unwrap();
    let dst_path = dst_dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();

    // Sub-case 1: Merge into an empty DB -> Err, zero items (no partial import).
    assert!(
        import_json(&dst, &bad_file_str, ImportMode::Merge)
            .await
            .is_err()
    );
    let items = db::queries::list_items(&dst, None, None, None)
        .await
        .unwrap();
    assert!(
        items.is_empty(),
        "failed restore must not leave a partial import behind"
    );

    // Sub-case 2: Replace into a DB with one pre-existing item -> Err, the item
    // survives (the DELETE was rolled back together with the inserts).
    let pre = db::queries::create_book(
        &dst,
        "Keep Me",
        None,
        Some(1990),
        None,
        &BookDetails {
            item_id: String::new(),
            author: None,
            pages: None,
            publisher: None,
            isbn: None,
            genres: None,
        },
    )
    .await
    .unwrap();
    assert!(
        import_json(&dst, &bad_file_str, ImportMode::Replace)
            .await
            .is_err()
    );
    let kept = db::queries::get_item(&dst, &pre.id).await.unwrap();
    assert!(
        kept.is_some(),
        "failed replace must roll back the DELETE of pre-existing items"
    );
    let items = db::queries::list_items(&dst, None, None, None)
        .await
        .unwrap();
    assert_eq!(items.len(), 1);
}

#[tokio::test]
async fn import_export_roundtrip_preserves_all_fields() {
    let src_dir = tempfile::tempdir().unwrap();
    let src_path = src_dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();

    let movie = db::queries::create_movie(
        &src,
        "Roundtrip Movie",
        Some("Побег из Шоушенка"),
        Some(1999),
        Some("movie desc"),
        &shelfie_tui::db::models::MovieDetails {
            item_id: String::new(),
            runtime_min: Some(139),
            countries: None,
            genres: None,
            edition_type: None,
            director: Some("David Fincher".into()),
        },
    )
    .await
    .unwrap();
    let cd = db::queries::create_cd(
        &src,
        "Roundtrip CD",
        None,
        Some(2001),
        None,
        &CdDetails {
            item_id: String::new(),
            artist: Some("Radiohead".into()),
            album_type: None,
            label: None,
            catalog_number: None,
            cd_format: None,
            disc_count: None,
            genres: Some("Rock".into()),
            countries: None,
            deezer_id: None,
            rating: None,
            comment: None,
        },
    )
    .await
    .unwrap();
    let game = db::queries::create_game(
        &src,
        "Roundtrip Game",
        None,
        Some(2018),
        None,
        &GameDetails {
            item_id: String::new(),
            platform: Some("PC".into()),
            developer: Some("CD Projekt".into()),
            publisher: None,
            genres: None,
            modes: None,
            cover_url: None,
        },
    )
    .await
    .unwrap();
    let book = db::queries::create_book(
        &src,
        "Roundtrip Book",
        None,
        Some(2021),
        None,
        &BookDetails {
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

    // Full user data on the movie: status, rating, comment, started_at, finished_at.
    db::queries::update_user_status(&src, &movie.id, "done")
        .await
        .unwrap();
    db::queries::update_user_rating(&src, &movie.id, Some(9))
        .await
        .unwrap();
    sqlx::query("UPDATE user_item SET comment=?2, started_at=?3, finished_at=?4 WHERE item_id=?1")
        .bind(&movie.id)
        .bind("rewatch yearly")
        .bind("2026-01-01")
        .bind("2026-01-05")
        .execute(&src)
        .await
        .unwrap();

    // Cover on the book.
    db::queries::save_cover(&src, &book.id, b"roundtrip-cover-bytes")
        .await
        .unwrap();

    let file = src_dir.path().join("backup.json");
    let file_str = file.to_string_lossy().to_string();
    assert_eq!(export_json(&src, &file_str).await.unwrap(), 4);

    let dst_dir = tempfile::tempdir().unwrap();
    let dst_path = dst_dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();
    let s = import_json(&dst, &file_str, ImportMode::Merge)
        .await
        .unwrap();
    assert_eq!(s.imported, 4);
    assert_eq!(s.skipped, 0);

    let items = db::queries::list_items(&dst, None, None, None)
        .await
        .unwrap();
    assert_eq!(items.len(), 4);

    // Core item fields survive for every type.
    let m = db::queries::get_item(&dst, &movie.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(m.title, "Roundtrip Movie");
    assert_eq!(m.original_title.as_deref(), Some("Побег из Шоушенка"));
    assert_eq!(m.year, Some(1999));
    assert_eq!(m.description.as_deref(), Some("movie desc"));
    let c = db::queries::get_item(&dst, &cd.id).await.unwrap().unwrap();
    assert_eq!(c.title, "Roundtrip CD");
    assert_eq!(c.year, Some(2001));
    let g = db::queries::get_item(&dst, &game.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(g.title, "Roundtrip Game");
    assert_eq!(g.year, Some(2018));
    let b = db::queries::get_item(&dst, &book.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(b.title, "Roundtrip Book");
    assert_eq!(b.year, Some(2021));

    // Movie details + full user data.
    let md = db::queries::get_movie_details(&dst, &movie.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(md.runtime_min, Some(139));
    assert_eq!(md.director.as_deref(), Some("David Fincher"));
    let u = db::queries::get_user_item(&dst, &movie.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(u.status, "done");
    assert_eq!(u.rating, Some(9));
    assert_eq!(u.comment.as_deref(), Some("rewatch yearly"));
    assert_eq!(u.started_at.as_deref(), Some("2026-01-01"));
    assert_eq!(u.finished_at.as_deref(), Some("2026-01-05"));

    // CD details.
    let cdd = db::queries::get_cd_details(&dst, &cd.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(cdd.artist.as_deref(), Some("Radiohead"));
    assert_eq!(cdd.genres.as_deref(), Some("Rock"));

    // Game details.
    let gd = db::queries::get_game_details(&dst, &game.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(gd.platform.as_deref(), Some("PC"));
    assert_eq!(gd.developer.as_deref(), Some("CD Projekt"));

    // Book details + cover.
    let bd = db::queries::get_book_details(&dst, &book.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(bd.author.as_deref(), Some("Andy Weir"));
    assert_eq!(bd.pages, Some(476));
    let cover = db::queries::get_cover(&dst, &book.id).await.unwrap();
    assert_eq!(cover.as_deref(), Some(&b"roundtrip-cover-bytes"[..]));
}

#[tokio::test]
async fn import_rejects_unsupported_version() {
    let dir = tempfile::tempdir().unwrap();
    let src_path = dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();
    let item = db::queries::create_movie(
        &src,
        "Versioned",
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
    db::queries::save_cover(&src, &item.id, b"bytes")
        .await
        .unwrap();

    let file = dir.path().join("backup.json");
    let file_str = file.to_string_lossy().to_string();
    export_json(&src, &file_str).await.unwrap();

    // Bump the version field to an unsupported value.
    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file_str).unwrap()).unwrap();
    value["version"] = serde_json::Value::from(999);
    let bad = dir.path().join("bad-version.json");
    let bad_str = bad.to_string_lossy().to_string();
    std::fs::write(&bad_str, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    let dst_path = dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();

    let res = import_json(&dst, &bad_str, ImportMode::Merge).await;
    assert!(res.is_err(), "unsupported version must fail the import");
    let items = db::queries::list_items(&dst, None, None, None)
        .await
        .unwrap();
    assert!(items.is_empty(), "failed import must not touch the DB");
}
