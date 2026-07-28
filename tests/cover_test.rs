mod common;
use shelfie_tui::db::models::MovieDetails;

#[tokio::test]
async fn test_cover_path_in_db() {
    let (pool, _tmpdir) = common::setup_db().await;
    let details = MovieDetails {
        item_id: String::new(),
        runtime_min: Some(120),
        countries: Some("США".into()),
        genres: None,
        edition_type: Some("Blu-ray".into()),
        director: Some("Кристофер Нолан".into()),
        cover_path: Some("covers/test-id.jpg".into()),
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

    let loaded = shelfie_tui::db::queries::get_movie_details(&pool, &item.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(loaded.cover_path, Some("covers/test-id.jpg".into()));

    // Cleanup
    shelfie_tui::db::queries::delete_item(&pool, &item.id)
        .await
        .unwrap();
}
