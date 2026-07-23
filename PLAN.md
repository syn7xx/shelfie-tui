# Shelfie-TUI: План Разработки

## 1. Спецификация

Менеджер домашней библиотеки в терминале (Rust + [ratatui](https://ratatui.rs)). Vim-клавиши + стрелки.

| Тип     | Источник                | Форматы                                      |
|---------|-------------------------|----------------------------------------------|
| Фильмы  | film.ru (HTML скрейп)   | DVD, Blu-ray, 4K UHD                         |
| Книги   | Open Library / ISBNdb   | Твёрдая/мягкая обложка, эл., аудио           |
| Игры    | IGDB / Mobygames        | PC, PlayStation, Xbox, Nintendo              |
| Музыка  | Deezer API / MusicBrainz| CD, Digipak, Vinyl, Cassette, Digital        |

**Возможности**: CRUD, парсинг метаданных, парсинг по URL, ручное добавление, фильтрация/поиск, статусы (planned/in_progress/done/dropped), рейтинг 1–10, локальный SQLite, мультиязычность RU/EN, экспорт JSON/CSV.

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
│   ├── db/                  # models.rs, queries.rs
│   ├── provider/            # film_ru, deezer, open_library, igdb, musicbrainz
│   ├── tui/
│   │   ├── state.rs, theme.rs
│   │   ├── components/      # list, input, modal, status_bar, tabs, search_bar, form
│   │   └── screens/         # library, detail, add_item, add_manual, edit_item, settings, help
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

### Фаза 1: MVP (Фильмы + CD)

**1.1 БД**: свои модели (LibraryItem, MovieDetails, CdDetails, UserItem), sqlx-запросы CRUD, миграции, init при старте.

**1.2 Парсеры**: `film_ru.rs` (film.ru скрейпинг), `deezer.rs` (Deezer API).

**1.3 Базовый UI**: таблица (название, год, статус, рейтинг), навигация ↑↓/PgUp/PgDn/Home/End, вкладки `1`–`4`, фильтр по статусу `f`, поиск `/`, статус-бар.

**1.4 Добавление**: экран `add_item` (поиск в провайдере → выбор → авто-заполнение), парсинг по URL, ручное добавление `add_manual`.

**1.5 Детальный просмотр**: экран `detail` (все поля), изменение статуса/рейтинга, удаление с подтверждением.

**1.6 Тема**: тёмная схема (dracula/tokyo-night), цветовые акценты по типам, индикаторы статуса.

---

### Фаза 2: Alpha (Книги + Игры)

**2.1 Книги**: миграция `book_details`, модель, парсер `open_library.rs`, форма добавления.

**2.2 Игры**: миграция `game_details`, модель, парсер `igdb.rs`, форма добавления.

**2.3 TUI**: 4 активные вкладки, фильтрация по формату, специфичные поля в detail.

---

### Фаза 3: Beta (UX)
Мышь, модальное подтверждение удаления, тосты-уведомления, оффлайн-режим, `config.toml`, CLI-аргументы, tracing в файл, импорт/экспорт JSON, README, юнит-тесты.

---

### Фаза 4: Release
CI/CD (Linux/macOS/Windows), релизные билды, пакеты (.deb/.rpm/homebrew/AUR), changelog, скриншоты, e2e-тесты.

---

## 5. Модель данных

```
library_items  (id, item_type, title, original_title, year, description, created_at, updated_at)
movie_details  (item_id, runtime_min, countries, genres, edition_type)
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
| `e`               | Редактировать                       |
| `d`               | Удалить (с подтверждением)          |
| `s`               | Изменить статус                     |
| `r`               | Изменить рейтинг                    |
| `/`               | Поиск                               |
| `f`               | Фильтр по статусу                   |
| `F`               | Сброс фильтров                      |
| `Tab`/`Shift+Tab` | Переключение фокуса                 |
| `PgUp`/`PgDn`     | Скролл страницами                   |
| `Home`/`End`      | Начало / конец списка               |
| `h`/`?`           | Помощь                              |

## 7. Статус

- [x] Репозиторий
- [x] План
- [x] Фаза 0: Scaffold
- [ ] Фаза 1: MVP
- [ ] Фаза 2: Alpha
- [ ] Фаза 3: Beta
- [ ] Фаза 4: Release
