//! Integration tests for the CLI export/import dispatch.
//! These spawn the real `shelfie-tui` binary and are therefore slower than unit tests.

use shelfie_tui::backup::{Backup, export_json};
use shelfie_tui::db;
use shelfie_tui::db::models::{CdDetails, MovieDetails};

fn bin() -> std::process::Command {
    std::process::Command::new(env!("CARGO_BIN_EXE_shelfie-tui"))
}

#[tokio::test]
async fn cli_export_writes_backup_file() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("src.db");
    let db_path_str = db_path.to_string_lossy().to_string();
    let pool = db::init(&db_path_str).await.unwrap();
    let item = db::queries::create_movie(
        &pool,
        "CLI Movie",
        None,
        Some(2020),
        None,
        &MovieDetails {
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
    db::queries::save_cover(&pool, &item.id, b"cli-cover-bytes")
        .await
        .unwrap();
    pool.close().await;

    let out = dir.path().join("backup.json");
    let out_str = out.to_string_lossy().to_string();
    let output = bin()
        .args(["--db", &db_path_str, "--export", &out_str])
        .output()
        .unwrap();
    assert!(output.status.success(), "export must succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Exported 1 items"), "stdout: {stdout}");

    let raw = std::fs::read_to_string(&out_str).unwrap();
    let parsed: Backup = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed.items.len(), 1);
    assert!(
        parsed.items[0].cover_base64.is_some(),
        "cover must be embedded as base64"
    );
}

#[tokio::test]
async fn cli_import_merges_into_empty_db() {
    let dir = tempfile::tempdir().unwrap();
    let src_path = dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();
    db::queries::create_movie(
        &src,
        "CLI Import Movie",
        None,
        Some(2021),
        None,
        &MovieDetails {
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
    let file = dir.path().join("backup.json");
    let file_str = file.to_string_lossy().to_string();
    export_json(&src, &file_str).await.unwrap();
    src.close().await;

    let dst_path = dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let output = bin()
        .args(["--db", &dst_path_str, "--import", &file_str])
        .output()
        .unwrap();
    assert!(output.status.success(), "import must succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Imported 1 items, skipped 0"),
        "stdout: {stdout}"
    );

    let dst = db::init(&dst_path_str).await.unwrap();
    let items = db::queries::list_items(&dst, Some("movie"), None, None)
        .await
        .unwrap();
    assert_eq!(items.len(), 1, "the movie must be merged into the empty DB");
}

#[tokio::test]
async fn cli_import_replace_wipes_existing() {
    let dir = tempfile::tempdir().unwrap();
    let src_path = dir.path().join("src.db");
    let src_path_str = src_path.to_string_lossy().to_string();
    let src = db::init(&src_path_str).await.unwrap();
    db::queries::create_movie(
        &src,
        "CLI Replace Movie",
        None,
        Some(2022),
        None,
        &MovieDetails {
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
    let file = dir.path().join("backup.json");
    let file_str = file.to_string_lossy().to_string();
    export_json(&src, &file_str).await.unwrap();
    src.close().await;

    let dst_path = dir.path().join("dst.db");
    let dst_path_str = dst_path.to_string_lossy().to_string();
    let dst = db::init(&dst_path_str).await.unwrap();
    // Pre-existing unrelated item that the replace mode must wipe.
    db::queries::create_cd(
        &dst,
        "Old CD",
        None,
        Some(1990),
        None,
        &CdDetails {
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
    dst.close().await;

    let output = bin()
        .args(["--db", &dst_path_str, "--import", &file_str, "--replace"])
        .output()
        .unwrap();
    assert!(output.status.success(), "replace import must succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Imported 1 items, skipped 0"),
        "stdout: {stdout}"
    );

    let dst = db::init(&dst_path_str).await.unwrap();
    let movies = db::queries::list_items(&dst, Some("movie"), None, None)
        .await
        .unwrap();
    let cds = db::queries::list_items(&dst, Some("cd"), None, None)
        .await
        .unwrap();
    assert_eq!(movies.len(), 1, "the movie must be imported");
    assert_eq!(cds.len(), 0, "replace mode must wipe the pre-existing CD");
}

#[test]
fn cli_rejects_export_import_conflict() {
    let output = bin()
        .args(["--export", "out.json", "--import", "in.json"])
        .output()
        .unwrap();
    assert!(
        !output.status.success(),
        "conflicting flags must be rejected"
    );
}

#[test]
fn cli_requires_import_for_replace() {
    let output = bin().arg("--replace").output().unwrap();
    assert!(!output.status.success(), "--replace requires --import");
}
