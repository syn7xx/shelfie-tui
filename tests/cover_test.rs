mod common;
use shelfie_tui::db::models::MovieDetails;

#[tokio::test]
async fn test_cover_blob_in_db() {
    let (pool, _tmpdir) = common::setup_db().await;
    let details = MovieDetails {
        item_id: String::new(),
        runtime_min: Some(120),
        countries: Some("США".into()),
        genres: None,
        edition_type: Some("Blu-ray".into()),
        director: Some("Кристофер Нолан".into()),
    };
    let item = shelfie_tui::db::queries::create_movie(
        &pool,
        "Тестовый фильм",
        None,
        Some(2020),
        None,
        &details,
    )
    .await
    .unwrap();

    // Save a cover blob and read it back.
    let bytes: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0a, 0x1a, 0x0a];
    shelfie_tui::db::queries::save_cover(&pool, &item.id, &bytes)
        .await
        .unwrap();

    let loaded = shelfie_tui::db::queries::get_cover(&pool, &item.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(loaded, bytes);

    // Overwriting replaces the blob.
    let bytes2: Vec<u8> = vec![0xff, 0xd8, 0xff, 0xe0];
    shelfie_tui::db::queries::save_cover(&pool, &item.id, &bytes2)
        .await
        .unwrap();
    let loaded2 = shelfie_tui::db::queries::get_cover(&pool, &item.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(loaded2, bytes2);

    // Deleting the item cascades to the cover.
    shelfie_tui::db::queries::delete_item(&pool, &item.id)
        .await
        .unwrap();
    let gone = shelfie_tui::db::queries::get_cover(&pool, &item.id)
        .await
        .unwrap();
    assert!(gone.is_none());
}
