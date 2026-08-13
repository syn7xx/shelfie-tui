use std::str::FromStr;

use shelfie_tui::provider::ProviderName;
use shelfie_tui::tui::state::ItemType;

#[test]
fn provider_name_roundtrip() {
    assert_eq!(ProviderName::FilmRu.as_str(), "film-ru");
    assert_eq!(
        ProviderName::from_str("film-ru").unwrap(),
        ProviderName::FilmRu
    );
    assert_eq!(ProviderName::from_str("tmdb").unwrap(), ProviderName::Tmdb);
    assert_eq!(
        ProviderName::from_str("musicbrainz").unwrap(),
        ProviderName::MusicBrainz
    );
    assert_eq!(
        ProviderName::from_str("openlibrary").unwrap(),
        ProviderName::OpenLibrary
    );
    assert!(ProviderName::from_str("unknown").is_err());
}

#[test]
fn provider_defaults_and_availability() {
    assert_eq!(
        ProviderName::default_for(ItemType::Movie),
        ProviderName::FilmRu
    );
    assert_eq!(
        ProviderName::default_for(ItemType::Book),
        ProviderName::Wikipedia
    );
    assert_eq!(
        ProviderName::available_for(ItemType::Game),
        &[ProviderName::Wikipedia][..]
    );
    assert_eq!(
        ProviderName::available_for(ItemType::Movie),
        &[ProviderName::FilmRu, ProviderName::Tmdb][..]
    );
}
