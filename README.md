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

## Управление

Поддерживается как клавиатура, так и **мышь**: клик по вкладкам, элементам списка, результатам поиска и кнопкам действий.

| Клавиша           | Действие                              |
|-------------------|---------------------------------------|
| `q`/`Esc`         | Выход / назад                         |
| `←`/`→`           | Вкладки: Фильмы, Книги, Игры, Музыка  |
| `↑`/`↓`           | Навигация (карусель)                   |
| `Enter`           | Детальный просмотр / подтвердить      |
| `a`               | Добавить (поиск)                      |
| `d`               | Удалить (с подтверждением)            |
| `s`               | Статус: план → в процессе → готово → брошено |
| `r`               | Рейтинг 1–10                          |
| `/`               | Поиск по библиотеке                   |
| `f`               | Фильтр по статусу (фильмы/книги/игры) |
| `F`               | Сброс фильтров                        |
| `t`               | Сменить тему                          |
| `?`               | Справка                               |
| `PgUp`/`PgDn`     | Скролл страницами                     |
| `Home`/`End`      | Начало / конец списка                 |

## Тестирование

```bash
# все тесты (67 штук: детали, библиотека, добавление, статусы, темы, ...)
cargo test
```

Тесты используют termwright — PTY-based фреймворк для интеграционного тестирования TUI.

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
| Линтер         | `cargo clippy --all-targets -- -D warnings`|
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
├── main.rs              # точка входа, CLI (clap)
├── lib.rs
├── app/                 # AppState + event-loop + обработка ввода
│   ├── mod.rs
│   ├── input_add.rs
│   ├── input_detail.rs
│   └── input_library.rs
├── config.rs            # конфигурация
├── error.rs             # типы ошибок
├── db/                  # БД: модели, запросы
│   ├── mod.rs           # init, миграции
│   ├── models.rs        # MovieDetails, CdDetails, GameDetails, BookDetails
│   ├── queries.rs       # CRUD: library_items, user_item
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
├── provider/            # парсеры внешних API
│   ├── mod.rs           # SearchResult, MovieData, CdData, GameData, BookData
│   ├── film_ru.rs       # film.ru (HTML)
│   ├── deezer.rs        # Deezer JSON API
│   └── wikipedia.rs     # Wikipedia API (игры + книги)
└── tui/                 # UI: экраны, компоненты, тема
    ├── state.rs         # UiState, ItemType, DetailData, константы
    ├── theme.rs         # Theme, ThemeName
    ├── components/      # scrollbar, modal_frame
    └── screens/
        ├── library/     # mod.rs, movie.rs, book.rs, game.rs, cd.rs
        ├── detail/      # mod.rs, movie.rs, book.rs, game.rs, cd.rs, helpers.rs
        ├── add_item/    # mod.rs, movie.rs, book.rs
        └── help.rs
```

### Миграции БД

Миграции хранятся в `migrations/` и применяются автоматически при первом запуске через `sqlx::migrate!`. На данный момент одна миграция — `0001_init.sql` — создаёт всю схему.
