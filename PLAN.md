# Shelfie-TUI: План Разработки

## 1. Спецификация

Менеджер домашней библиотеки в терминале (Rust + [ratatui](https://ratatui.rs)). Vim-клавиши + стрелки.

| Тип     | Источник                | Форматы                                      |
|---------|-------------------------|----------------------------------------------|
| Фильмы  | film.ru (HTML скрейп)   | DVD, Blu-ray, 4K UHD                         |
| Книги   | Open Library / ISBNdb   | Твёрдая/мягкая обложка, эл., аудио           |
| Игры    | IGDB / Mobygames        | PC, PlayStation, Xbox, Nintendo              |
| Музыка  | Deezer API / MusicBrainz| CD, Digipak, Vinyl, Cassette, Digital        |

**Возможности**: CRUD, парсинг метаданных, парсинг по URL, ручное добавление, фильтрация/поиск, статусы (planned/in_progress/done/dropped) — только для фильмов/книг/игр, рейтинг 1–10, локальный SQLite, мультиязычность RU/EN, экспорт JSON/CSV, конфигурируемые темы.

**Не в скоупе**: клиент-сервер, облако, GUI.

## 2. Технологический Стек

| Компонент     | Крейт                          |
|---------------|--------------------------------|
| TUI           | `ratatui` + `crossterm`        |
| HTTP          | `reqwest`                      |
| HTML-парсинг  | `scraper`                      |
| JSON          | `serde` + `serde_json`         |
| БД (SQLite)   | `sqlx`                          |
| UUID          | `uuid`                         |
| Логи          | `tracing` + `tracing-subscriber`|
| CLI           | `clap`                         |
| Дата/время    | `time`                         |
| Асинхр.       | `tokio`                        |

## 3. Структура Проекта

```
shelfie-tui/
├── Cargo.toml
├── migrations/              # SQL-миграции
├── src/
│   ├── main.rs
│   ├── app.rs               # AppState + event-loop
│   ├── error.rs
│   ├── config.rs            # Конфигурация приложения (тема, настройки)
│   ├── db/                  # models.rs, queries.rs
│   ├── provider/            # film_ru, deezer, open_library, igdb, musicbrainz
│   ├── tui/
│   │   ├── mod.rs
│   │   ├── state.rs         # UiState, ListItem, DetailData, хоткеи
│   │   ├── theme.rs         # Theme palette + style-хелперы
│   │   ├── components/      # scrollbar, modal_frame
│   │   └── screens/
│   │       ├── mod.rs
│   │       ├── library/     # mod.rs (оркестр), movie.rs, cd.rs
│   │       ├── detail/      # mod.rs (оркестр), movie.rs, cd.rs, helpers.rs
│   │       └── add_item.rs
│   └── config.rs
└── assets/i18n/             # ru.json, en.json
```

## 4. Фазы

### Фаза 0: Scaffold
- [x] Репозиторий GitHub
- [x] `cargo init`
- [x] `Cargo.toml` с зависимостями
- [x] SQL-миграции (свои, независимые)
- [x] `main.rs` — запуск TUI + обработка ошибок
- [x] `AppState` + event-loop (выход: `q`/`Esc`)
- [x] `.gitignore`

---

### Фаза 1: MVP (Фильмы + Музыка)

**1.1 БД**: свои модели (LibraryItem, MovieDetails, CdDetails, UserItem), sqlx-запросы CRUD, миграции, init при старте. ✅

**1.2 Парсеры**: `film_ru.rs` (film.ru скрейпинг), `deezer.rs` (Deezer API). ✅

**1.3 Визуальный дизайн**: тема Tokyo Night, emoji-иконки (🎬📖🎮🎵🔍💿⚠), скруглённые рамки, зебра-строки, скроллбар, модальные окна. ✅

**1.4 Таблица**: колонки зависят от вкладки — для фильмов: Название, Год, Статус, Издание, ★; для музыки: Название, Год, Артист, Тип, ★. ✅

**1.5 Добавление**: экран `add_item` (поиск → выбор → издание для фильмов), проверка дубликатов по названию+году, уведомление об ошибке. ✅

**1.6 Детальный просмотр**: тип-специфичные экраны — фильмы: ● статус, ★ рейтинг, ⏱ хронометраж, 🎬 режиссёр; музыка: Лейбл, Формат, Жанры. ✅

**1.7 Декомпозиция**: `library/{movie,cd}.rs` и `detail/{movie,cd}.rs` — разделение рендеринга по типам. ✅

**1.8 Поддержка тем**: несколько встроенных тем (Tokyo Night, Catppuccin, Dracula), переключение в runtime через `t`. ✅

---

### Фаза 2: Alpha (Книги + Игры)

**2.1 Книги**: миграция `book_details`, модель, парсер `open_library.rs`, форма добавления, свой `library/book.rs` + `detail/book.rs`.

**2.2 Игры**: миграция `game_details`, модель, парсер `igdb.rs`, форма добавления, свой `library/game.rs` + `detail/game.rs`.

**2.3 TUI**: все 4 вкладки активны, фильтрация по формату, тип-специфичные поля в таблице и деталях.

---

### Фаза 3: Beta (UX)
Мышь, тосты-уведомления (2 сек), оффлайн-режим, `config.toml`, CLI-аргументы, tracing в файл, импорт/экспорт JSON, README, юнит-тесты.

---

### Фаза 4: Release
CI/CD (Linux/macOS/Windows), релизные билды, пакеты (.deb/.rpm/homebrew/AUR), changelog, скриншоты, e2e-тесты.

---

## 5. Модель данных

```
library_items  (id, item_type, title, original_title, year, description, created_at, updated_at)
movie_details  (item_id, runtime_min, countries, genres, edition_type, director)
cd_details     (item_id, artist, album_type, label, catalog_number, cd_format, disc_count, genres, countries, deezer_id, rating, comment)
book_details   (item_id, isbn, authors, publisher, pages, language, book_format)
game_details   (item_id, platform, developer, publisher, genres, modes)
user_item      (item_id, status, rating, comment, started_at, finished_at)
app_settings   (key, value)
```

## 6. Хоткеи

| Клавиша           | Действие                            |
|-------------------|-------------------------------------|
| `q`/`Esc`         | Выход / назад                       |
| `1`–`4`           | Вкладки: Movies, Books, Games, Music|
| `↑`/`↓`, `j`/`k` | Навигация                           |
| `Enter`           | Детальный просмотр / подтвердить    |
| `a`               | Добавить                            |
| `d`               | Удалить (с подтверждением)          |
| `s`               | Изменить статус (не для музыки)     |
| `r`               | Изменить рейтинг                    |
| `/`               | Поиск                               |
| `f`               | Фильтр по статусу (не для музыки)   |
| `F`               | Сброс фильтров                      |
| `t`               | Сменить тему (Tokyo Night → Catppuccin → Dracula) |
| `PgUp`/`PgDn`     | Скролл страницами                   |
| `Home`/`End`      | Начало / конец списка               |

## 7. Статус

- [x] Репозиторий
- [x] План
- [x] Фаза 0: Scaffold
- [x] Фаза 1: MVP (фильмы + музыка, Tokyo Night, декомпозиция, темы)
- [ ] Фаза 2: Alpha
- [ ] Фаза 3: Beta
- [ ] Фаза 4: Release
