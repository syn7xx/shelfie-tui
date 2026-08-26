# Shelfie-TUI: План Разработки

## 1. Спецификация

Менеджер домашней библиотеки в терминале (Rust + [ratatui](https://ratatui.rs)). Управление стрелками.

| Тип     | Источник               | Форматы                                      |
|---------|------------------------|----------------------------------------------|
| Фильмы  | film.ru (HTML скрейп)  | DVD, Blu-ray, 4K UHD                         |
| Книги   | Wikipedia (ru)         | Твёрдая/мягкая обложка, эл., аудио           |
| Игры    | Wikipedia (ru)         | PC, PlayStation, Xbox Series, Nintendo Switch, 3DS |
| Музыка  | Deezer API             | CD, Digipak, Vinyl, Cassette, Digital        |

**Возможности**: CRUD, парсинг метаданных через внешние источники, фильтрация/поиск, статусы (planned/in_progress/done/dropped) — для фильмов/книг/игр, рейтинг 1–10, локальный SQLite, настройки (`config.toml`): тема, язык (ru/en), видимые вкладки, провайдеры.

**Не в скоупе**: клиент-сервер, облако, GUI.

## 2. Технологический Стек

| Компонент      | Крейт                           |
|----------------|---------------------------------|
| TUI            | `ratatui` + `crossterm`         |
| HTTP           | `reqwest`                       |
| HTML-парсинг   | `scraper`                       |
| JSON           | `serde` + `serde_json`          |
| БД (SQLite)    | `sqlx`                          |
| UUID           | `uuid`                          |
| Логи           | `log` + `flexi_logger`          |
| CLI            | `clap`                          |
| Асинхр.        | `tokio`                         |
| Pre-commit     | `lefthook` (npm)                |

## 3. Структура Проекта

```
shelfie-tui/
├── Cargo.toml
├── lefthook.yml              # pre-commit: fmt, clippy, test
├── package.json              # lefthook как dev-зависимость
├── migrations/               # миграция 0001_init.sql (единая)
├── src/
│   ├── main.rs               # точка входа + CLI (--db, --export, --import, --replace)
│   ├── lib.rs
│   ├── app/                  # AppState + event-loop + ввод
│   │   ├── mod.rs
│   │   ├── input_add.rs
│   │   ├── input_detail.rs
│   │   ├── input_library.rs
│   │   └── input_settings.rs
│   ├── error.rs
│   ├── config.rs             # config.toml: тема, язык, вкладки, провайдеры
│   ├── backup.rs             # JSON-экспорт/импорт: export_json, import_json, ImportMode
│   ├── i18n/                 # Message-ключи + ru/en переводы
│   │   ├── mod.rs
│   │   ├── ru.rs
│   │   └── en.rs
│   ├── db/
│   │   ├── mod.rs
│   │   ├── models.rs         # LibraryItem, MovieDetails, CdDetails, GameDetails, BookDetails
│   │   ├── queries.rs        # CRUD: library_items + user_item + обложки
│   │   ├── cover.rs          # обложки: save_cover, get_cover (BLOB в SQLite)
│   │   ├── movie.rs
│   │   ├── cd.rs
│   │   ├── game.rs
│   │   └── book.rs
│   ├── items/                # Сохранение из результатов поиска
│   │   ├── mod.rs            # save_from_provider, download_cover_and_save
│   │   ├── movies.rs
│   │   ├── cds.rs
│   │   ├── games.rs
│   │   └── books.rs
│   ├── logging.rs            # файловое логирование (log + flexi_logger, ротация)
│   ├── provider/
│   │   ├── mod.rs            # SearchResult, MovieData, CdData, GameData, BookData
│   │   ├── film_ru.rs        # film.ru HTML-скрейпинг (поиск + детали)
│   │   ├── deezer.rs         # Deezer JSON API (поиск + детали)
│   │   └── wikipedia.rs      # Wikipedia API: поиск + детали для игр и книг
│   └── tui/
│       ├── mod.rs
│       ├── state.rs          # UiState, ListItem, DetailData, ItemType, константы
│       ├── theme.rs          # Theme palette + ThemeName (FromStr)
│       ├── components/       # scrollbar, modal_frame
│       └── screens/
│           ├── mod.rs
│           ├── library/      # mod.rs, movie.rs, book.rs, game.rs, cd.rs
│           ├── detail/       # mod.rs, movie.rs, book.rs, game.rs, cd.rs, helpers.rs
│           ├── add_item/     # mod.rs, movie.rs, book.rs, cd.rs
│           ├── settings/     # mod.rs, general.rs, tabs.rs, providers.rs, data.rs
│           └── help.rs
├── tests/                    # Интеграционные тесты
│   ├── common/
│   ├── add_item.rs
│   ├── backup.rs
│   ├── config.rs
│   ├── cover_test.rs
│   ├── detail.rs
│   ├── help.rs
│   ├── library.rs
│   ├── provider.rs
│   ├── settings.rs
│   ├── state.rs
│   └── theme.rs
└── scripts/                  # Shell-хуки (резерв)
```

## 4. Фазы

### Фаза 0: Scaffold
- [x] Репозиторий GitHub
- [x] `cargo init`
- [x] `Cargo.toml` с зависимостями
- [x] SQL-миграции
- [x] `main.rs` — запуск TUI + обработка ошибок
- [x] `AppState` + event-loop (выход: `q`/`Esc`)
- [x] `.gitignore`

---

### Фаза 1: MVP (Фильмы + Музыка)
- [x] **БД**: LibraryItem, MovieDetails, CdDetails, UserItem, sqlx CRUD
- [x] **Парсеры**: `film_ru.rs` (HTML), `deezer.rs` (JSON API)
- [x] **Дизайн**: Tokyo Night, emoji (🎬📖🎮💿), скруглённые рамки, скроллбар
- [x] **Таблица**: колонки по типам (фильмы: Название, Год, Статус, Издание, ★; музыка: Название, Год, Артист, Тип, ★)
- [x] **Добавление**: поиск → выбор → пикер издания/платформы, проверка дубликатов
- [x] **Детали**: тип-специфичные экраны, статус, рейтинг, описания
- [x] **Декомпозиция**: `library/{movie,cd}.rs`, `detail/{movie,cd}.rs`
- [x] **Темы**: Tokyo Night, Catppuccin, Dracula, переключение `t`
- [x] **ItemType enum**: Movie, Book, Game, Cd — замена строковых литералов
- [x] **FromStr trait**: реализован для ItemType и ThemeName
- [x] **Clippy**: все warnings в src/ исправлены
- [x] **Pre-commit**: lefthook (cargo fmt → clippy → test)

---

### Фаза 2: Alpha (Книги + Игры)

**2.1 Игры**:
- [x] Модель `GameDetails`: platform, developer, publisher, genres, modes, cover_url
- [x] Парсер `wikipedia.rs`: поиск через Wikipedia API + парсинг карточки игры
- [x] Поиск фильтруется категорией `Компьютерные_игры_по_алфавиту`
- [x] Платформенный пикер: PC, PS3/4/5, Xbox Series/One/360, Switch, 3DS
- [x] Обложки: скачивание из Wikipedia, отображение в деталях
- [x] Детальный просмотр: `detail/game.rs` (🎮 платформа, 👨‍💻 разработчик, 🏢 издатель, описание)
- [x] Таблица игр: `library/game.rs` — колонки Название, Год, Статус, Платформа, ★
- [x] Дубликаты: проверка по названию + платформе

**2.2 Книги**:
- [x] Модель `BookDetails`: author, pages, publisher, isbn, genres
- [x] Парсер `wikipedia.rs`: поиск через Wikipedia API + парсинг карточки книги
- [x] Поиск фильтруется категорией `Книги_по_алфавиту`
- [x] Обложки: скачивание из Wikipedia, отображение в деталях
- [x] Детальный просмотр: `detail/book.rs` (👤 автор, 🏢 издательство, ISBN, страницы, жанры, описание)
- [x] Таблица книг: `library/book.rs` — колонки Название, Год, Автор, Статус, ★
- [x] Форма добавления: `add_item/book.rs`

**2.3 TUI**:
- [x] Все 4 вкладки активны
- [x] Тип-специфичные статусы: фильмы — смотрю/готово, книги — читаю/прочитано, игры — играю/пройдено
- [x] Тип-специфичные поля в таблице и деталях

---

### Фаза 3: Beta (UX)
- [x] Мышь
- [x] Тосты-уведомления (2 сек)
- [ ] Оффлайн-режим
- [x] `config.toml` (тема, язык, вкладки, провайдеры, TMDB API-ключ)
- [x] Окно настроек (`o`): тема, язык, видимые вкладки, выбор провайдера
- [x] i18n (ru/en) — все строки интерфейса через `i18n::Message`
- [x] Импорт/экспорт JSON
- [x] tracing в файл (log + flexi_logger, ротация daily/по размеру, RUST_LOG)
- [x] Карусельная навигация (зацикливание ↑/↓ в списках)
- [x] Интеграционные тесты (89 тестов)

---

### Фаза 4: Release
- [ ] CI/CD (Linux/macOS/Windows)
- [ ] Релизные билды
- [ ] Пакеты (.deb/.rpm/homebrew/AUR)
- [ ] Changelog
- [ ] Скриншоты
- [ ] E2E-тесты

---

## 5. Модель данных

```sql
library_items  (id, item_type, title, original_title, year, description, created_at, updated_at)
movie_details  (item_id, runtime_min, countries, genres, edition_type, director)
cd_details     (item_id, artist, album_type, label, catalog_number, cd_format, disc_count, genres, countries, deezer_id, rating, comment)
game_details   (item_id, platform, developer, publisher, genres, modes, cover_url)
book_details   (item_id, author, pages, publisher, isbn, genres)
covers         (item_id, data BLOB)  -- обложки хранятся в БД
user_item      (item_id, status, rating, comment, started_at, finished_at)
app_settings   (key, value)
```

### ItemType enum

```rust
pub enum ItemType { Movie, Book, Game, Cd }
// as_str(), FromStr trait, is_detailed() — Movie | Book | Cd | Game
```

### PLATFORMS

```rust
pub const PLATFORMS: [&str; 9] = [
    "PC", "PlayStation 5", "PlayStation 4", "PlayStation 3",
    "Xbox Series", "Xbox One", "Xbox 360",
    "Nintendo Switch", "Nintendo 3DS",
];
```

## 6. Хоткеи

| Клавиша           | Действие                            |
|-------------------|-------------------------------------|
| `q`/`Esc`         | Выход / назад                       |
| `←`/`→`           | Вкладки: Фильмы, Книги, Игры, Музыка|
| `↑`/`↓`           | Навигация (карусель)                 |
| `Enter`           | Детальный просмотр / подтвердить    |
| `a`               | Добавить (поиск)                    |
| `d`               | Удалить (с подтверждением)          |
| `s`               | Статус (в деталях; не для музыки)   |
| `r`               | Рейтинг (в деталях)                 |
| `/`               | Поиск по библиотеке                 |
| `f`               | Фильтр по статусу (не для музыки)   |
| `F`               | Сброс фильтров                      |
| `t`               | Сменить тему                        |
| `o`               | Открыть настройки                   |
| `?`/`h`           | Справка                             |
| `PgUp`/`PgDn`     | Скролл страницами                   |
| `Home`/`End`      | Начало / конец списка               |

Статусы — `план → в процессе → готово → брошено`; названия стадий зависят от типа: фильмы — смотрю/готово, книги — читаю/прочитано, игры — играю/пройдено.

## 7. Провайдеры

Провайдер выбирается для каждого типа в настройках (`o`) и хранится в `config.toml`. На данный момент выбор не влияет на поиск — поиск жёстко закреплён за реализованным парсером.

| Тип     | Доступны в настройках                   | Реализован парсер | Поиск / детали                              |
|---------|-----------------------------------------|-------------------|---------------------------------------------|
| Фильмы  | film.ru (по умолч.), TMDB               | `film_ru.rs`      | `film.ru/search` (HTML) / `film.ru/movies/*` |
| Музыка  | Deezer (по умолч.), MusicBrainz         | `deezer.rs`       | `api.deezer.com/search/album` / `album/:id` |
| Игры    | Wikipedia                               | `wikipedia.rs`    | `ru.wikipedia.org/w/api.php` / `wiki/*`     |
| Книги   | Wikipedia (по умолч.), OpenLibrary      | `wikipedia.rs`    | `ru.wikipedia.org/w/api.php` / `wiki/*`     |

Для TMDB, MusicBrainz и OpenLibrary парсеры ещё не реализованы.

## 8. Статус

- [x] Репозиторий
- [x] План
- [x] Фаза 0: Scaffold
- [x] Фаза 1: MVP (фильмы + музыка, темы, декомпозиция)
- [x] Фаза 2: Alpha (игры ✅, книги ✅)
- [ ] Фаза 3: Beta (осталось: оффлайн-режим)
- [ ] Фаза 4: Release
