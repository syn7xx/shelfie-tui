# Shelfie-TUI

Менеджер домашней библиотеки в терминале (Rust + ratatui).

## Запуск

```bash
# dev-режим (быстрая проверка без запуска)
cargo check

# запуск
cargo run

# release-сборка
cargo build --release
./target/release/shelfie-tui
```

Требования: **Rust >= 1.85**. Установка через [rustup](https://rustup.rs).

### Флаг `--db`

```bash
# своя БД
cargo run -- --db my_library.db

# по умолчанию ~/.shelfie-tui/shelfie.db
cargo run
```

### Резервное копирование

Библиотеку можно экспортировать в JSON-файл и восстановить из него — через CLI или из настроек (TUI).

**CLI** (операция выполняется, и программа завершается):

```bash
# полный экспорт всей библиотеки в JSON
cargo run -- --export backup.json

# импорт с объединением (по умолчанию): существующие записи не изменяются, новые добавляются
cargo run -- --import backup.json

# полное восстановление: текущая библиотека заменяется содержимым файла
cargo run -- --import backup.json --replace
```

`--export` и `--import` взаимоисключающие; `--replace` работает только вместе с `--import`. Операции применяются к текущей БД (см. флаг `--db`). В файл попадают все записи с деталями, статусами, рейтингами и обложками (Base64).

**TUI**: Настройки (`o`) → раздел **Данные**:

- **Путь к файлу** — путь к JSON-файлу (по умолчанию `~/.shelfie-tui/backup.json`, редактируется);
- **Экспорт в JSON** — полный экспорт библиотеки;
- **Импорт из JSON** — диалог с выбором режима: **Заменить** (полное восстановление), **Слить** (объединение) или **Отмена**.

### Настройки

Конфигурация хранится в `~/.shelfie-tui/config.toml` (создаётся при первом запуске). Окно настроек (`o`) позволяет менять: тему, язык (ru/en), видимые вкладки, провайдер метаданных для каждого типа, API-ключ TMDB.

Разделы окна настроек: **Общие**, **Вкладки**, **Провайдеры**, **Данные** (путь к файлу, экспорт и импорт — см. «Резервное копирование») и **О приложении**.

### Логи

Логи пишутся в `~/.shelfie-tui/logs/`. Ротация — раз в день или при достижении 1 МБ (что раньше); хранятся последние 7 файлов. Файлы именуются с меткой времени, например `shelfie_r2026-08-26_12-27-05.log`. Уровень логирования управляется переменной `RUST_LOG` (по умолчанию `info`).

```bash
# больше деталей
RUST_LOG=debug cargo run

# максимум деталей (включая HTTP-ответы и парсинг)
RUST_LOG=trace cargo run
```

## Управление

Поддерживается как клавиатура, так и **мышь**: клик по вкладкам, элементам списка, результатам поиска и кнопкам действий.

| Клавиша           | Действие                                        |
|-------------------|-------------------------------------------------|
| `q`/`Esc`         | Выход / назад                                   |
| `←`/`→`           | Вкладки: Фильмы, Книги, Игры, Музыка            |
| `↑`/`↓`           | Навигация (карусель)                            |
| `Enter`           | Детальный просмотр / подтвердить                |
| `a`               | Добавить (поиск)                                |
| `d`               | Удалить (с подтверждением)                      |
| `s`               | Статус (в деталях; не для музыки)               |
| `r`               | Рейтинг 1–10 (в деталях)                        |
| `/`               | Поиск по библиотеке                             |
| `f`               | Фильтр по статусу (фильмы/книги/игры)           |
| `F`               | Сброс фильтров                                  |
| `t`               | Сменить тему                                    |
| `o`               | Настройки (тема, язык, вкладки, провайдеры)     |
| `?`/`h`           | Справка                                         |
| `PgUp`/`PgDn`     | Скролл страницами                               |
| `Home`/`End`      | Начало / конец списка                           |

Статусы — `план → в процессе → готово → брошено`; названия стадий зависят от типа: фильмы — смотрю/готово, книги — читаю/прочитано, игры — играю/пройдено. Для музыки (CD) статусы не используются.

## Тестирование

```bash
# все тесты (89 штук: библиотека, детали, добавление, настройки, темы, логи, ...)
cargo test
```

Интеграционные тесты рендерят экраны в in-memory буфер через `ratatui::backend::TestBackend` и проверяют итоговый текст.

## Разработка

```bash
git clone git@github.com:syn7xx/shelfie-tui.git
cd shelfie-tui

# Установить lefthook и активировать pre-commit проверки
npm install

cargo run
```

### Pre-commit хуки

Через [lefthook](https://github.com/evilmartians/lefthook) при каждом коммите авто-запускаются:

| Проверка       | Команда                                    |
|----------------|--------------------------------------------|
| Форматирование | `cargo fmt -- --check`                     |
| Линтер         | `cargo clippy --lib --bins -- -D warnings` |
| Тесты          | `cargo test`                               |

Срабатывают только при изменении `.rs` файлов (`glob: "*.rs"`).

```bash
# ручной запуск
npx lefthook run pre-commit

# пропустить хуки разово
LEFTHOOK=0 git commit -m "wip"
```

### Структура

```
src/
├── main.rs              # точка входа, CLI (clap: --db, --export, --import, --replace)
├── lib.rs
├── app/                 # AppState + event-loop + обработка ввода
│   ├── mod.rs
│   ├── input_add.rs
│   ├── input_detail.rs
│   ├── input_library.rs
│   └── input_settings.rs
├── config.rs            # config.toml: тема, язык, вкладки, провайдеры, TMDB-ключ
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
├── items/               # сохранение из результатов поиска
│   ├── mod.rs           # save_from_provider, download_cover_and_save
│   ├── movies.rs
│   ├── cds.rs
│   ├── games.rs
│   └── books.rs
├── logging.rs           # файловое логирование (log + flexi_logger)
├── provider/            # парсеры внешних API
│   ├── mod.rs           # ProviderName, SearchResult, MovieData, CdData, GameData, BookData
│   ├── film_ru.rs       # film.ru (HTML)
│   ├── deezer.rs        # Deezer JSON API
│   └── wikipedia.rs     # Wikipedia API (игры + книги)
└── tui/                 # UI: экраны, компоненты, тема
    ├── mod.rs
    ├── state.rs         # UiState, ItemType, DetailData, константы
    ├── theme.rs         # Theme, ThemeName
    ├── components/      # scrollbar, modal_frame
    └── screens/
        ├── mod.rs
        ├── library/     # mod.rs, movie.rs, book.rs, game.rs, cd.rs
        ├── detail/      # mod.rs, movie.rs, book.rs, game.rs, cd.rs, helpers.rs
        ├── add_item/    # mod.rs, movie.rs, cd.rs, book.rs
        ├── settings/    # mod.rs, general.rs, tabs.rs, providers.rs, data.rs
        └── help.rs
```

### Миграции БД

Миграции хранятся в `migrations/` и применяются автоматически при первом запуске через `sqlx::migrate!`. На данный момент одна миграция — `0001_init.sql` — создаёт всю схему.
