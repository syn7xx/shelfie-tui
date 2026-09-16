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
    assert_eq!(back.cover_dir, "");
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
    assert_eq!(cfg.cover_dir, "", "missing cover_dir falls back to empty");
}

#[test]
fn visible_indices_respect_toggles_and_fallback_to_all() {
    let mut cfg = Config::default();
    assert_eq!(cfg.tabs.visible_indices(), vec![0, 1, 2, 3]);
    assert_eq!(cfg.tabs.visible_count(), 4);

    cfg.tabs.book = false;
    cfg.tabs.cd = false;
    assert_eq!(cfg.tabs.visible_indices(), vec![0, 2]);
    assert_eq!(cfg.tabs.visible_count(), 2);

    // Defensive: even an invalid all-hidden config never yields zero tabs.
    cfg.tabs.movie = false;
    cfg.tabs.game = false;
    assert_eq!(cfg.tabs.visible_count(), 0);
    assert_eq!(cfg.tabs.visible_indices(), vec![0, 1, 2, 3]);
}
