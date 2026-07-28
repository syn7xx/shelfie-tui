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

# по умолчанию shelfie.db
cargo run
```

## Управление

| Клавиша   | Действие |
|-----------|----------|
| `q`/`Esc` | Выход    |

## Тестирование

```bash
# интеграционные тесты (используют termwright — PTY-based, аналог Playwright)
cargo build
cargo test --test integration -- --test-threads=1
```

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

| Проверка | Команда |
|----------|---------|
| Форматирование | `cargo fmt -- --check` |
| Линтер | `cargo clippy --all-targets -- -D warnings` |
| Тесты | `cargo test` |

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
