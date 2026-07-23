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

Требования: **Rust >= 1.80**. Установка через [rustup](https://rustup.rs).

## Управление

| Клавиша   | Действие |
|-----------|----------|
| `q`/`Esc` | Выход    |

## Разработка

```bash
git clone git@github.com:syn7xx/shelfie-tui.git
cd shelfie-tui
cargo run
```

### Структура

```
src/
├── main.rs       # точка входа
├── app.rs        # AppState + event-loop
├── error.rs      # типы ошибок
├── config.rs     # конфигурация
├── db/           # БД: модели, запросы
├── provider/     # парсеры внешних API
└── tui/          # UI: экраны, компоненты, тема
```

### Миграции БД

```bash
# установить sqlx-cli
cargo install sqlx-cli

# создать БД
sqlx db create --database-url sqlite:./shelfie.db

# накатить миграции
sqlx migrate run --database-url sqlite:./shelfie.db
```
