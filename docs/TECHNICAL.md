# Техническая документация Shelfie-TUI

## Требования и сборка

- Rust >= 1.85 (edition 2024), установка через [rustup](https://rustup.rs).
- Сборка и запуск:

```bash
cargo check                 # быстрая проверка компиляции
cargo run                   # запуск TUI
cargo build --release       # release-сборка
./target/release/shelfie-tui
```

## CLI

Аргументы разбираются через `clap`:

| Флаг | Описание |
|---|---|
| `--db <PATH>` | Путь к файлу SQLite. По умолчанию `~/.shelfie-tui/shelfie.db`. Каталог создаётся автоматически, `~/` раскрывается в домашний. |
| `--export <FILE>` | Экспортировать всю библиотеку в JSON и выйти. |
| `--import <FILE>` | Импортировать JSON и выйти. |
| `--replace` | Только вместе с `--import`: полностью заменить текущую библиотеку содержимым файла. |

`--export` и `--import` взаимоисключающие.

### Резервное копирование из командной строки

```bash
# полный экспорт в JSON
cargo run -- --export backup.json

# импорт с объединением (по умолчанию): существующие записи не изменяются, новые добавляются
cargo run -- --import backup.json

# полное восстановление: текущая библиотека заменяется содержимым файла
cargo run -- --import backup.json --replace
```

- Операции применяются к БД, выбранной через `--db`.
- В файл попадают все записи с деталями, статусами, рейтингами и обложками (Base64).
- Формат: `version` (сейчас `1`), `exported_at`, `items[]` с `item_type`, `details` (tagged enum `movie` / `cd` / `game` / `book`), `user`, `cover_base64`.
- Файл пишется атомарно (временный файл + `rename`).
- Импорт проверяет версию файла; при несовпадении возвращает ошибку.

### Резервное копирование из TUI

Настройки (`o`) → раздел **Данные**:

- **Путь к файлу** — путь к JSON-файлу (по умолчанию `~/.shelfie-tui/backup.json`, редактируется);
- **Экспорт в JSON** — полный экспорт библиотеки;
- **Импорт из JSON** — диалог с выбором режима: **Заменить** (полное восстановление), **Слить** (объединение) или **Отмена**.

## Конфигурация

Файл `~/.shelfie-tui/config.toml` создаётся при первом запуске. Если запущена старая версия с таблицами `[providers]` / `[tmdb]`, неизвестные поля игнорируются.

```toml
theme = "tokyo-night"     # tokyo-night | catppuccin | dracula
language = "ru"           # ru | en
cover_dir = ""            # последний каталог в файловом браузере обложек

[tabs]
movie = true
book = true
game = true
cd = true
```

Окно настроек (`o`) содержит разделы: **Общие** (тема, язык), **Вкладки** (видимость вкладок, хотя бы одна должна остаться), **Данные** (бэкапы) и **О приложении** (версия).

## Логи

Логи пишутся в `~/.shelfie-tui/logs/`. Ротация — раз в день или при достижении 1 МБ (что раньше); хранятся последние 7 файлов. Файлы именуются с меткой времени, например `shelfie_r2026-08-26_12-27-05.log`. Уровень логирования управляется переменной `RUST_LOG` (по умолчанию `info`).

```bash
RUST_LOG=debug cargo run   # больше деталей
RUST_LOG=trace cargo run   # максимум деталей (включая HTTP-ответы и парсинг)
```

## Структура проекта

```
src/
├── main.rs              # точка входа, CLI (clap: --db, --export, --import, --replace)
├── lib.rs
├── app/                 # AppState + event-loop + обработка ввода
│   ├── mod.rs
│   ├── input_add.rs
│   ├── input_detail.rs
│   ├── input_form.rs    # форма ручного ввода / редактирования
│   ├── input_library.rs
│   ├── input_picker.rs  # файловый браузер обложек
│   └── input_settings.rs
├── config.rs            # config.toml: тема, язык, вкладки, cover_dir
├── error.rs             # типы ошибок
├── backup.rs            # JSON-бэкап: export_json, import_json (схема, ~, атомарная запись)
├── i18n/                # Message-ключи + переводы ru/en
│   ├── mod.rs
│   ├── ru.rs
│   └── en.rs
├── db/                  # БД: модели, запросы
│   ├── mod.rs           # init, миграции
│   ├── models.rs        # LibraryItem, UserItem, MovieDetails, CdDetails, GameDetails, BookDetails
│   ├── queries.rs       # CRUD: library_items, user_item + обложки (BLOB)
│   ├── cover.rs         # обложки: save_cover, get_cover (BLOB в SQLite)
│   ├── movie.rs
│   ├── cd.rs
│   ├── game.rs
│   └── book.rs
├── items/               # сохранение из результатов поиска и ручных записей
│   ├── mod.rs           # save_from_provider, download_cover_and_save
│   ├── manual.rs        # ручное создание/обновление записей оффлайн
│   ├── movies.rs
│   ├── cds.rs
│   ├── games.rs
│   └── books.rs
├── logging.rs           # файловое логирование (log + flexi_logger)
├── provider/            # парсеры внешних API
│   ├── mod.rs           # SearchResult, MovieData, CdData, GameData, BookData
│   ├── film_ru.rs       # film.ru (HTML)
│   ├── deezer.rs        # Deezer JSON API
│   └── wikipedia.rs     # Wikipedia API (игры + книги)
└── tui/                 # UI: экраны, компоненты, тема
    ├── mod.rs
    ├── state.rs         # UiState, ItemType, DetailData, константы
    ├── theme.rs         # Theme, ThemeName
    ├── text.rs          # перенос/позиционирование текста в формах
    ├── file_picker.rs   # файловый браузер (логика)
    ├── components/      # scrollbar, modal_frame
    └── screens/
        ├── mod.rs
        ├── library/     # mod.rs, movie.rs, book.rs, game.rs, cd.rs
        ├── detail/      # mod.rs, movie.rs, book.rs, game.rs, cd.rs, helpers.rs
        ├── add_item/    # mod.rs, movie.rs, cd.rs, book.rs
        ├── item_form/   # mod.rs — общая форма ручного ввода/редактирования
        ├── cover_picker.rs
        ├── settings/    # mod.rs, general.rs, tabs.rs, data.rs
        └── help.rs
```

## Провайдеры и формы

Провайдеры фиксированы по типу записи:

| Тип | Источник |
|---|---|
| Фильмы | film.ru (HTML) |
| Музыка (CD) | Deezer JSON API |
| Игры | Wikipedia API |
| Книги | Wikipedia API |

- Ручной ввод доступен с экрана добавления (`a` → `Tab`) и работает без сети.
- Форма общая для добавления и редактирования (`input_form.rs` / `item_form`), поддерживает многострочное описание, прокрутку и файловый браузер обложек.
- Обложка хранится в БД как BLOB (`covers.data`), в бэкап попадает в Base64.
- Файловый браузер показывает только папки и `.png`/`.jpg`/`.jpeg`/`.webp`; превью готовится только по `Space`; каталог открытия запоминается в `cover_dir`.
- Дубликаты отсекаются и при добавлении, и при редактировании (с исключением самой записи).
- Темы: Tokyo Night (по умолчанию), Catppuccin Mocha, Dracula.

## Миграции БД

Хранятся в `migrations/` и применяются автоматически при первом запуске через `sqlx::migrate!`. Сейчас одна миграция — `0001_init.sql` — создаёт всю схему: `library_items`, `user_item`, `covers`, `movie_details`, `cd_details`, `game_details`, `book_details`, `app_settings`.

## Тестирование

```bash
# все тесты (218: библиотека, детали, добавление, ручной ввод, редактирование,
# браузер обложек, настройки, темы, логи, CLI, ...)
cargo test
```

- Все тесты лежат в `tests/`.
- Интеграционные тесты рендерят экраны в in-memory буфер через `ratatui::backend::TestBackend` и проверяют итоговый текст.
- `tests/cli.rs` запускает реальный бинарник (`CARGO_BIN_EXE_shelfie-tui`) для проверки `--export` / `--import` / `--replace`.

## Разработка

```bash
git clone https://github.com/syn7xx/shelfie-tui.git
cd shelfie-tui

# Установить lefthook и активировать pre-commit проверки
npm install

cargo run
```

### Pre-commit хуки

Через [lefthook](https://github.com/evilmartians/lefthook) при каждом коммите авто-запускаются:

| Проверка | Команда |
|---|---|
| Форматирование | `cargo fmt -- --check` |
| Линтер | `cargo clippy --lib --bins -- -D warnings` |
| Тесты | `cargo test` |

Срабатывают только при изменении `.rs` файлов (`glob: "*.rs"`).

```bash
# ручной запуск
npx lefthook run pre-commit

# пропустить хуки разово
LEFTHOOK=0 git commit -m "wip"
```

### CI и релизы

- `.github/workflows/ci.yml` — на push в `main` и pull request: `cargo fmt -- --check`, clippy, `cargo test --locked`, release-сборка на Linux, macOS и Windows.
- `.github/workflows/release.yml` — по тегу `v*`: собирает и прикладывает бинарники для Linux, macOS и Windows.

### Документация и ассеты

- Логотип: `docs/logo.svg` (исходник) и `docs/logo.png`.
- Скриншоты экранов: `docs/screenshots/*.png`.
