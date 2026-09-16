use serde::{Deserialize, Serialize};

use crate::i18n::Locale;
use crate::provider::ProviderName;
use crate::tui::state::ItemType;

/// Top-level application configuration, persisted to `config.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub language: Locale,
    #[serde(default)]
    pub tabs: TabsConfig,
    #[serde(default)]
    pub providers: ProvidersConfig,
    #[serde(default)]
    pub tmdb: TmdbConfig,
    /// Last directory used by the cover file browser (empty = fall back to home).
    #[serde(default)]
    pub cover_dir: String,
}

fn default_theme() -> String {
    "tokyo-night".into()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            language: Locale::Ru,
            tabs: TabsConfig::default(),
            providers: ProvidersConfig::default(),
            tmdb: TmdbConfig::default(),
            cover_dir: String::new(),
        }
    }
}

/// Which tabs are visible in the library.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabsConfig {
    pub movie: bool,
    pub book: bool,
    pub game: bool,
    pub cd: bool,
}

impl Default for TabsConfig {
    fn default() -> Self {
        Self {
            movie: true,
            book: true,
            game: true,
            cd: true,
        }
    }
}

impl TabsConfig {
    pub fn get(&self, item_type: ItemType) -> bool {
        match item_type {
            ItemType::Movie => self.movie,
            ItemType::Book => self.book,
            ItemType::Game => self.game,
            ItemType::Cd => self.cd,
        }
    }

    pub fn set(&mut self, item_type: ItemType, value: bool) {
        match item_type {
            ItemType::Movie => self.movie = value,
            ItemType::Book => self.book = value,
            ItemType::Game => self.game = value,
            ItemType::Cd => self.cd = value,
        }
    }

    pub fn visible_count(&self) -> usize {
        [self.movie, self.book, self.game, self.cd]
            .iter()
            .filter(|v| **v)
            .count()
    }

    /// Indices (into `crate::tui::state::ITEM_TYPES`) of the tabs that should be
    /// rendered, in display order. Never empty: falls back to all tabs if the
    /// config is somehow left with none visible (UI prevents this normally).
    pub fn visible_indices(&self) -> Vec<usize> {
        let indices: Vec<usize> = crate::tui::state::ITEM_TYPES
            .iter()
            .enumerate()
            .filter(|(_, item_type)| self.get(**item_type))
            .map(|(i, _)| i)
            .collect();

        if indices.is_empty() {
            (0..crate::tui::state::ITEM_TYPES.len()).collect()
        } else {
            indices
        }
    }
}

/// Selected metadata provider per entity type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvidersConfig {
    pub movie: ProviderName,
    pub cd: ProviderName,
    pub game: ProviderName,
    pub book: ProviderName,
}

impl Default for ProvidersConfig {
    fn default() -> Self {
        Self {
            movie: ProviderName::default_for(ItemType::Movie),
            cd: ProviderName::default_for(ItemType::Cd),
            game: ProviderName::default_for(ItemType::Game),
            book: ProviderName::default_for(ItemType::Book),
        }
    }
}

impl ProvidersConfig {
    pub fn get(&self, item_type: ItemType) -> ProviderName {
        match item_type {
            ItemType::Movie => self.movie,
            ItemType::Book => self.book,
            ItemType::Game => self.game,
            ItemType::Cd => self.cd,
        }
    }

    pub fn set(&mut self, item_type: ItemType, value: ProviderName) {
        match item_type {
            ItemType::Movie => self.movie = value,
            ItemType::Book => self.book = value,
            ItemType::Game => self.game = value,
            ItemType::Cd => self.cd = value,
        }
    }
}

/// TMDB-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TmdbConfig {
    pub api_key: String,
}

impl Config {
    pub fn path(data_dir: &str) -> String {
        format!("{}/config.toml", data_dir)
    }

    /// Load config from `data_dir`, creating it with defaults on first run.
    /// Returns `(config, created)`.
    pub fn load(data_dir: &str) -> Result<(Self, bool), String> {
        let path = Self::path(data_dir);
        if !std::path::Path::new(&path).exists() {
            let cfg = Self::default();
            cfg.save(data_dir)?;
            return Ok((cfg, true));
        }
        let raw = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let cfg: Config = toml::from_str(&raw).map_err(|e| e.to_string())?;
        Ok((cfg, false))
    }

    /// Atomically write config to `data_dir` (temp file + rename).
    pub fn save(&self, data_dir: &str) -> Result<(), String> {
        let path = Self::path(data_dir);
        let tmp = format!("{path}.tmp");
        let raw = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, raw).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(())
    }
}
