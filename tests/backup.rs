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
