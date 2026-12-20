# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- CI workflow (fmt, clippy, tests, release build) for Linux, macOS and Windows.
- Release workflow: builds and attaches binaries for Linux, macOS and Windows on version tags.
- JSON backup export/import via CLI (`--export`, `--import`, `--replace`) and TUI settings.
- Offline manual item entry (`Tab` on the add screen) with built-in cover file browser.
- Editing existing library items (`e` on the detail screen) with prefilled metadata,
  multiline description, scrolling form, cursor navigation and cover replacement.
- Mouse support, toast notifications, i18n (ru/en), config.toml, file logging.
- Game and book support backed by the Wikipedia API.
- Logo (`docs/logo.svg`, `docs/logo.png`), screen screenshots in `docs/screenshots/`
  and a technical guide in `docs/TECHNICAL.md`; `README.md` rewritten in plain language.

### Changed
- Metadata providers are fixed per item type (film.ru, Deezer, Wikipedia); the unused
  provider selection, TMDB API key option and unimplemented providers were removed.

### Fixed
- Ignore key release events on Windows so each key press is handled once.
- Cover path assertion in `tests/form_input.rs` no longer assumes a `/` separator.

### Removed
- OpenSpec documents and `.opencode` skills/commands.
- `PLAN.md` development plan (tracked in issues/CHANGELOG instead).
- Unimplemented provider entries (TMDB, MusicBrainz, OpenLibrary) from config and settings.

## [0.1.0]

### Added
- Initial scaffold: TUI (ratatui + crossterm), SQLite storage (sqlx), movie and music
  providers, themes (Tokyo Night, Catppuccin, Dracula), settings, help screen, tests.
