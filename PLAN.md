# Shelfie-TUI: План Разработки

## 1. Спецификация

Менеджер домашней библиотеки в терминале (Rust + [ratatui](https://ratatui.rs)). Vim-клавиши + стрелки.

| Тип     | Источник                     | Форматы                                      |
|---------|------------------------------|----------------------------------------------|
| Фильмы  | film.ru (HTML скрейп)        | DVD, Blu-ray, 4K UHD                         |
| Книги   | Open Library / Wikipedia     | Твёрдая/мягкая обложка, эл., аудио           |
| Игры    | Wikipedia (ru) / HTML скрейп | PC, PlayStation, Xbox, Nintendo, Switch, 3DS |
| Музыка  | Deezer API                   | CD, Digipak, Vinyl, Cassette, Digital        |

**Возможности**: CRUD, парсинг метаданных через внешние источники, фильтрация/поиск, статусы (planned/in_progress/done/dropped) — для фильмов/книг/игр, рейтинг 1–10, локальный SQLite, мультиязычность RU/EN, экспорт JSON/CSV, конфигурируемые темы.

**Не в скоупе**: клиент-сервер, облако, GUI.

## 2. Технологический Стек

| Компонент     | Крейт                          |
|---------------|--------------------------------|
| TUI           | `ratatui` + `crossterm`        |
| HTTP          | `reqwest`                      |
| HTML-парсинг  | `scraper`                      |
| JSON          | `serde` + `serde_json`         |
| БД (SQLite)   | `sqlx`                         |
| UUID          | `uuid`                         |
| Логи          | `tracing` + `tracing-subscriber`|
| CLI           | `clap`                         |
| Асинхр.       | `tokio`                        |
| Pre-commit    | `lefthook` (npm)               |

## 3. Структура Проекта

```
shelfie-tui/
├── Cargo.toml
├── lefthook.yml              # pre-commit: fmt, clippy, test
├── package.json              # lefthook как dev-зависимость
├── migrations/               # SQL-миграции (0001–0008)
├── src/
│   ├── main.rs
│   ├── app.rs                # AppState + event-loop
│   ├── error.rs
│   ├── config.rs             # Конфигурация (пока пустой)
│   ├── db/
│   │   ├── mod.rs
│   │   ├── models.rs         # LibraryItem, MovieDetails, CdDetails, GameDetails, UserItem
│   │   └── queries.rs        # CRUD-запросы
│   ├── provider/
│   │   ├── mod.rs            # SearchResult, MovieData, CdData, GameData
│   │   ├── film_ru.rs        # film.ru HTML-скрейпинг (поиск + детали)
│   │   ├── deezer.rs         # Deezer JSON API (поиск + детали)
│   │   └── wikipedia.rs      # Wikipedia HTML-скрейпинг (поиск + детали для игр)
│   └── tui/
│       ├── mod.rs
│       ├── state.rs          # UiState, ListItem, DetailData, ItemType, константы
│       ├── theme.rs          # Theme palette + ThemeName (FromStr)
│       ├── components/       # scrollbar, modal_frame
│       └── screens/
│           ├── mod.rs
│           ├── library/      # mod.rs, movie.rs, cd.rs, game.rs
│           ├── detail/       # mod.rs, movie.rs, cd.rs, game.rs, helpers.rs
│           ├── add_item/     # mod.rs, movie.rs, cd.rs
│           └── help.rs
├── tests/                    # Интеграционные тесты (termwright)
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
- [x] **Дизайн**: Tokyo Night, emoji (🎬📖🎮🎵), скруглённые рамки, скроллбар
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
- [x] Миграция `game_details` (0005), `cover_path` (0008)
- [x] Модель `GameDetails`: platform, developer, publisher, genres, modes, cover_url, cover_path
- [x] Парсер `wikipedia.rs`: поиск через Wikipedia API + парсинг карточки игры
- [x] Поиск фильтруется категорией `Компьютерные_игры_по_алфавиту`
- [x] Платформенный пикер: PC, PS3/4/5, Xbox 360/One/Series, Switch, 3DS
- [x] Обложки: скачивание из Wikipedia, отображение в деталях
- [x] Описание игры: первый абзац статьи
- [x] Детальный просмотр: `detail/game.rs` (🎮 платформа, 👨‍💻 разработчик, 🏢 издатель, описание)
- [x] Таблица игр: `library/game.rs` — колонки Название, Год, Статус, Платформа, ★
- [x] Дубликаты: проверка по названию + платформе

**2.2 Книги**:
- [ ] Миграция `book_details`
- [ ] Модель `BookDetails`
- [ ] Парсер `open_library.rs` или Wikipedia
- [ ] Форма добавления
- [ ] `library/book.rs` + `detail/book.rs`

**2.3 TUI**:
- [x] Все 4 вкладки активны (книги — заглушка)
- [x] Тип-специфичные поля в таблице и деталях

---

### Фаза 3: Beta (UX)
- [ ] Мышь
- [ ] Тосты-уведомления (2 сек)
- [ ] Оффлайн-режим
- [ ] `config.toml`
- [ ] CLI-аргументы
- [ ] tracing в файл
- [ ] Импорт/экспорт JSON
- [x] README
- [x] Юнит/интеграционные тесты (61 тест, termwright)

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
movie_details  (item_id, runtime_min, countries, genres, edition_type, director, cover_path)
cd_details     (item_id, artist, album_type, label, catalog_number, cd_format, disc_count, genres, countries, deezer_id, rating, comment, cover_path)
game_details   (item_id, platform, developer, publisher, genres, modes, cover_url, cover_path)
book_details   (item_id, isbn, authors, publisher, pages, language, book_format)
user_item      (item_id, status, rating, comment, started_at, finished_at)
app_settings   (key, value)
```

### ItemType enum

```rust
pub enum ItemType { Movie, Book, Game, Cd }
// as_str(), FromStr trait, is_detailed() — Movie | Cd | Game
```

### PLATFORMS

```rust
pub const PLATFORMS: [&str; 9] = [
    "PC", "PlayStation 5", "PlayStation 4", "PlayStation 3",
    "Xbox Series X|S", "Xbox One", "Xbox 360",
    "Nintendo Switch", "Nintendo 3DS",
];
```

## 6. Хоткеи

| Клавиша           | Действие                            |
|-------------------|-------------------------------------|
| `q`/`Esc`         | Выход / назад                       |
| `1`–`4`           | Вкладки: Movies, Books, Games, Music|
| `↑`/`↓`, `j`/`k` | Навигация                           |
| `Enter`           | Детальный просмотр / подтвердить    |
| `a`               | Добавить (поиск)                    |
| `d`               | Удалить (с подтверждением)          |
| `s`               | Изменить статус (не для музыки)     |
| `r`               | Изменить рейтинг                    |
| `/`               | Поиск по библиотеке                 |
| `f`               | Фильтр по статусу (не для музыки)   |
| `F`               | Сброс фильтров                      |
| `t`               | Сменить тему                        |
| `PgUp`/`PgDn`     | Скролл страницами                   |
| `Home`/`End`      | Начало / конец списка               |

## 7. Провайдеры

| Тип     | Файл               | Поиск                          | Детали                       |
|---------|--------------------|--------------------------------|------------------------------|
| Фильмы  | `film_ru.rs`       | `film.ru/search` (HTML)        | `film.ru/movies/*` (JSON-LD) |
| Музыка  | `deezer.rs`        | `api.deezer.com/search/album`  | `api.deezer.com/album/:id`   |
| Игры    | `wikipedia.rs`     | `ru.wikipedia.org/w/api.php`   | `ru.wikipedia.org/wiki/*`    |
| Книги   | — (пока нет)       | —                              | —                            |

## 8. Статус

- [x] Репозиторий
- [x] План
- [x] Фаза 0: Scaffold
- [x] Фаза 1: MVP (фильмы + музыка, темы, декомпозиция)
- [/] Фаза 2: Alpha (игры ✅, книги ❌)
- [ ] Фаза 3: Beta
- [ ] Фаза 4: Release
