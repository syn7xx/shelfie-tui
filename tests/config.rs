use shelfie_tui::config::Config;
use shelfie_tui::i18n::Locale;
use shelfie_tui::provider::ProviderName;
use shelfie_tui::tui::state::ItemType;

#[test]
fn default_roundtrip() {
    let cfg = Config::default();
    let raw = toml::to_string(&cfg).unwrap();
    let back: Config = toml::from_str(&raw).unwrap();
    assert_eq!(back.theme, "tokyo-night");
    assert_eq!(back.language, Locale::Ru);
    assert!(back.tabs.movie);
    assert_eq!(back.providers.get(ItemType::Movie), ProviderName::FilmRu);
}

#[test]
fn unknown_provider_falls_back_to_error_not_panic() {
    let raw = "[providers]\nmovie = \"bogus\"\n";
    let res: Result<Config, _> = toml::from_str(raw);
    assert!(res.is_err());
}

#[test]
fn missing_fields_fall_back_to_defaults() {
    let raw = "theme = \"dracula\"\n";
    let cfg: Config = toml::from_str(raw).unwrap();
    assert_eq!(cfg.theme, "dracula");
    assert_eq!(cfg.language, Locale::Ru);
    assert!(cfg.tabs.book);
    assert_eq!(cfg.providers.get(ItemType::Cd), ProviderName::Deezer);
}
