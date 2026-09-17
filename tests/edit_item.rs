mod common;

use shelfie_tui::db;
use shelfie_tui::db::models::{BookDetails, CdDetails, GameDetails, MovieDetails};
use shelfie_tui::i18n::Message;
use shelfie_tui::items::manual;
use shelfie_tui::tui::screens::item_form;
use shelfie_tui::tui::state::{AddMode, FormContext, ItemType, ManualForm, UiState};

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

fn movie_details(director: &str) -> MovieDetails {
    MovieDetails {
        item_id: String::new(),
        runtime_min: Some(148),
        countries: Some("США".into()),
        genres: Some("фантастика".into()),
        edition_type: Some("Blu-ray".into()),
        director: Some(director.into()),
    }
}

fn edit_state(item_type: ItemType, context: FormContext) -> UiState {
    let mut state = UiState::default();
    state.add_mode = AddMode::Manual;
    let mut form = ManualForm::new(item_type, "X".into());
    form.context = context;
    state.manual_form = Some(form);
    state
}

// ── update_* persists new values ──

#[test]
fn test_update_movie_changes_item_and_details() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Старое",
            None,
            Some(1999),
            None,
            &movie_details("Старый режиссёр"),
        ))
        .unwrap();

    rt.block_on(db::queries::update_movie(
        &pool,
        &item.id,
        "Новое",
        Some("Original"),
        Some(2010),
        Some("Описание"),
        &movie_details("Новый режиссёр"),
    ))
    .unwrap();

    let got = rt
        .block_on(db::queries::get_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.title, "Новое");
    assert_eq!(got.original_title.as_deref(), Some("Original"));
    assert_eq!(got.year, Some(2010));
    assert_eq!(got.description.as_deref(), Some("Описание"));

    let d = rt
        .block_on(db::queries::get_movie_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.runtime_min, Some(148));
    assert_eq!(d.director.as_deref(), Some("Новый режиссёр"));
    assert_eq!(d.edition_type.as_deref(), Some("Blu-ray"));
}

#[test]
fn test_update_book_changes_item_and_details() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let details = shelfie_tui::db::models::BookDetails {
        item_id: String::new(),
        author: Some("Старый автор".into()),
        pages: Some(100),
        publisher: Some("Издательство".into()),
        isbn: Some("000".into()),
        genres: Some("роман".into()),
    };
    let item = rt
        .block_on(db::queries::create_book(
            &pool,
            "Книга",
            None,
            Some(1966),
            None,
            &details,
        ))
        .unwrap();

    rt.block_on(db::queries::update_book(
        &pool,
        &item.id,
        "Книга 2",
        None,
        Some(2000),
        Some("Новое описание"),
        &shelfie_tui::db::models::BookDetails {
            item_id: String::new(),
            author: Some("Новый автор".into()),
            pages: Some(480),
            publisher: Some("Издательство 2".into()),
            isbn: Some("111".into()),
            genres: Some("сатира".into()),
        },
    ))
    .unwrap();

    let got = rt
        .block_on(db::queries::get_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.title, "Книга 2");
    assert_eq!(got.year, Some(2000));

    let d = rt
        .block_on(db::queries::get_book_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.author.as_deref(), Some("Новый автор"));
    assert_eq!(d.pages, Some(480));
    assert_eq!(d.isbn.as_deref(), Some("111"));
}

// ── Unmanaged columns survive an update ──

#[test]
fn test_update_cd_preserves_unmanaged_columns() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_cd(
            &pool,
            "Альбом",
            None,
            Some(2013),
            None,
            &CdDetails {
                item_id: String::new(),
                artist: Some("Артист".into()),
                album_type: Some("LP".into()),
                label: Some("Лейбл".into()),
                catalog_number: Some("CAT-1".into()),
                cd_format: Some("CD".into()),
                disc_count: Some(1),
                genres: Some("electronic".into()),
                countries: Some("Франция".into()),
                deezer_id: Some(42),
                rating: Some(7),
                comment: Some("заметка".into()),
            },
        ))
        .unwrap();

    rt.block_on(db::queries::update_cd(
        &pool,
        &item.id,
        "Альбом 2",
        None,
        Some(2014),
        None,
        &CdDetails {
            item_id: String::new(),
            artist: Some("Новый артист".into()),
            album_type: Some("Digipak".into()),
            label: Some("Новый лейбл".into()),
            catalog_number: Some("CAT-2".into()),
            cd_format: Some("Vinyl".into()),
            disc_count: Some(2),
            genres: Some("disco".into()),
            countries: None,
            deezer_id: None,
            rating: None,
            comment: None,
        },
    ))
    .unwrap();

    let d = rt
        .block_on(db::queries::get_cd_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.artist.as_deref(), Some("Новый артист"));
    assert_eq!(d.catalog_number.as_deref(), Some("CAT-2"));
    assert_eq!(d.disc_count, Some(2));
    assert_eq!(d.countries.as_deref(), Some("Франция"), "countries kept");
    assert_eq!(d.deezer_id, Some(42), "deezer_id kept");
    assert_eq!(d.rating, Some(7), "rating kept");
    assert_eq!(d.comment.as_deref(), Some("заметка"), "comment kept");
}

#[test]
fn test_update_game_ignores_genres_modes_and_keeps_cover_url() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_game(
            &pool,
            "Игра",
            None,
            Some(2015),
            None,
            &GameDetails {
                item_id: String::new(),
                platform: Some("PC".into()),
                developer: Some("Разработчик".into()),
                publisher: Some("Издатель".into()),
                genres: None,
                modes: None,
                cover_url: Some("https://example.com/cover.png".into()),
            },
        ))
        .unwrap();

    // create_game never writes genres/modes; seed them directly to mimic data
    // that could arrive from a backup import.
    rt.block_on(async {
        sqlx::query("UPDATE game_details SET genres = ?2, modes = ?3 WHERE item_id = ?1")
            .bind(&item.id)
            .bind("rpg")
            .bind("single")
            .execute(&pool)
            .await
            .unwrap()
    });

    rt.block_on(db::queries::update_game(
        &pool,
        &item.id,
        "Игра",
        None,
        Some(2015),
        None,
        &GameDetails {
            item_id: String::new(),
            platform: Some("PlayStation 5".into()),
            developer: Some("Новый разработчик".into()),
            publisher: Some("Новый издатель".into()),
            genres: Some("changed".into()),
            modes: Some("changed".into()),
            cover_url: None,
        },
    ))
    .unwrap();

    let d = rt
        .block_on(db::queries::get_game_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.platform.as_deref(), Some("PlayStation 5"));
    assert_eq!(d.developer.as_deref(), Some("Новый разработчик"));
    assert_eq!(d.publisher.as_deref(), Some("Новый издатель"));
    assert_eq!(d.genres.as_deref(), Some("rpg"), "genres untouched");
    assert_eq!(d.modes.as_deref(), Some("single"), "modes untouched");
    assert_eq!(
        d.cover_url.as_deref(),
        Some("https://example.com/cover.png"),
        "cover_url kept"
    );
}

// ── user_item is never touched by metadata updates ──

#[test]
fn test_update_movie_preserves_user_item() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Кристофер Нолан"),
        ))
        .unwrap();
    rt.block_on(db::queries::update_user_status(&pool, &item.id, "done"))
        .unwrap();
    rt.block_on(db::queries::update_user_rating(&pool, &item.id, Some(9)))
        .unwrap();

    rt.block_on(db::queries::update_movie(
        &pool,
        &item.id,
        "Начало (переиздание)",
        None,
        Some(2010),
        None,
        &movie_details("Кристофер Нолан"),
    ))
    .unwrap();

    let user = rt
        .block_on(db::queries::get_user_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(user.status, "done");
    assert_eq!(user.rating, Some(9));
}

// ── Localization ──

#[test]
fn test_edit_strings_are_localized_in_both_locales() {
    use shelfie_tui::i18n::{self, Locale};
    for key in [
        Message::EditItemTitle,
        Message::EditSaveRow,
        Message::EditManualHint,
        Message::EditCoverPresent,
        Message::HelpActEdit,
        Message::ToastUpdated,
    ] {
        assert!(!i18n::t(Locale::Ru, key).is_empty(), "missing ru string");
        assert!(!i18n::t(Locale::En, key).is_empty(), "missing en string");
    }
}

// ── load_form prefills from the store ──

#[test]
fn test_load_form_prefills_movie() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            Some("Inception"),
            Some(2010),
            Some("Описание"),
            &movie_details("Кристофер Нолан"),
        ))
        .unwrap();

    let form = manual::load_form(&pool, &rt, &item.id).unwrap();
    assert_eq!(form.context.item_id(), Some(item.id.as_str()));
    assert_eq!(form.text(Message::FieldTitle), "Начало");
    assert_eq!(form.text(Message::FieldOriginalTitle), "Inception");
    assert_eq!(form.text(Message::FieldYear), "2010");
    assert_eq!(form.text(Message::FieldDescription), "Описание");
    assert_eq!(form.text(Message::FieldDirector), "Кристофер Нолан");
    assert_eq!(form.text(Message::FieldRuntime), "148");
    assert_eq!(form.picker_value(Message::FieldEdition), Some("Blu-ray"));
}

#[test]
fn test_load_form_prefills_cd_including_fields_not_in_detail_data() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_cd(
            &pool,
            "Альбом",
            None,
            Some(2013),
            None,
            &CdDetails {
                item_id: String::new(),
                artist: Some("Артист".into()),
                album_type: Some("LP".into()),
                label: Some("Лейбл".into()),
                catalog_number: Some("CAT-1".into()),
                cd_format: Some("CD".into()),
                disc_count: Some(2),
                genres: Some("electronic".into()),
                countries: None,
                deezer_id: None,
                rating: None,
                comment: None,
            },
        ))
        .unwrap();

    let form = manual::load_form(&pool, &rt, &item.id).unwrap();
    assert_eq!(form.text(Message::FieldArtist), "Артист");
    assert_eq!(form.text(Message::FieldCatalogNumber), "CAT-1");
    assert_eq!(form.text(Message::FieldDiscCount), "2");
    assert_eq!(form.text(Message::FieldGenres), "electronic");
}

#[test]
fn test_load_form_prefills_game_platform_picker() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_game(
            &pool,
            "Игра",
            None,
            Some(2015),
            None,
            &GameDetails {
                item_id: String::new(),
                platform: Some("Xbox Series".into()),
                developer: Some("Разработчик".into()),
                publisher: Some("Издатель".into()),
                genres: None,
                modes: None,
                cover_url: None,
            },
        ))
        .unwrap();

    let form = manual::load_form(&pool, &rt, &item.id).unwrap();
    assert_eq!(
        form.picker_value(Message::FieldPlatform),
        Some("Xbox Series")
    );
    assert_eq!(form.text(Message::FieldDeveloper), "Разработчик");
}

#[test]
fn test_load_form_prefills_book() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_book(
            &pool,
            "Книга",
            None,
            Some(1966),
            None,
            &BookDetails {
                item_id: String::new(),
                author: Some("Автор".into()),
                pages: Some(480),
                publisher: Some("Издательство".into()),
                isbn: Some("ISBN-1".into()),
                genres: Some("роман".into()),
            },
        ))
        .unwrap();

    let form = manual::load_form(&pool, &rt, &item.id).unwrap();
    assert_eq!(form.text(Message::FieldAuthor), "Автор");
    assert_eq!(form.text(Message::FieldPages), "480");
    assert_eq!(form.text(Message::FieldIsbn), "ISBN-1");
}

#[test]
fn test_load_form_reports_existing_cover() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();
    rt.block_on(db::queries::save_cover(&pool, &item.id, b"bytes"))
        .unwrap();

    let form = manual::load_form(&pool, &rt, &item.id).unwrap();
    assert!(form.context.has_cover());

    let plain = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Матрица",
            None,
            Some(1999),
            None,
            &movie_details("Вачовски"),
        ))
        .unwrap();
    let form = manual::load_form(&pool, &rt, &plain.id).unwrap();
    assert!(!form.context.has_cover());
}

// ── Rendering by context ──

#[test]
fn test_create_form_renders_add_titles() {
    let mut state = edit_state(ItemType::Movie, FormContext::Create);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Добавить вручную"), "add title");
    assert!(text.contains("Сохранить"), "add save row");
}

#[test]
fn test_edit_form_renders_edit_titles() {
    let ctx = FormContext::Edit {
        item_id: "movie-1".into(),
        has_cover: false,
    };
    let mut state = edit_state(ItemType::Movie, ctx);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Редактирование"), "edit title");
    assert!(text.contains("Сохранить изменения"), "edit save row");
}

#[test]
fn test_edit_form_marks_existing_cover() {
    let ctx = FormContext::Edit {
        item_id: "movie-1".into(),
        has_cover: true,
    };
    let mut state = edit_state(ItemType::Movie, ctx);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("текущая обложка есть"), "cover marker");
}

// ── update_manual updates each type ──

fn edit_form(item_type: ItemType, id: &str, title: &str) -> ManualForm {
    let mut form = ManualForm::new(item_type, title.into());
    form.context = FormContext::Edit {
        item_id: id.into(),
        has_cover: false,
    };
    form
}

#[test]
fn test_update_manual_movie() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Старый"),
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Movie, &item.id, "Начало");
    form.set_value(Message::FieldTitle, "Начало (новое)");
    form.set_value(Message::FieldYear, "2011");
    form.set_value(Message::FieldDirector, "Новый");
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let got = rt
        .block_on(db::queries::get_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.title, "Начало (новое)");
    assert_eq!(got.year, Some(2011));
    let d = rt
        .block_on(db::queries::get_movie_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.director.as_deref(), Some("Новый"));
    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert_eq!(rows.len(), 1, "no second record created");
}

#[test]
fn test_update_manual_game() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_game(
            &pool,
            "Игра",
            None,
            Some(2015),
            None,
            &GameDetails {
                item_id: String::new(),
                platform: Some("PC".into()),
                developer: Some("Разработчик".into()),
                publisher: None,
                genres: None,
                modes: None,
                cover_url: None,
            },
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Game, &item.id, "Игра");
    form.set_picker(Message::FieldPlatform, Some("Nintendo Switch"));
    form.set_value(Message::FieldDeveloper, "Новый разработчик");
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let d = rt
        .block_on(db::queries::get_game_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.platform.as_deref(), Some("Nintendo Switch"));
    assert_eq!(d.developer.as_deref(), Some("Новый разработчик"));
}

#[test]
fn test_update_manual_book() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_book(
            &pool,
            "Книга",
            None,
            Some(1966),
            None,
            &BookDetails {
                item_id: String::new(),
                author: Some("Автор".into()),
                pages: Some(100),
                publisher: None,
                isbn: None,
                genres: None,
            },
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Book, &item.id, "Книга");
    form.set_value(Message::FieldAuthor, "Новый автор");
    form.set_value(Message::FieldPages, "480");
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let d = rt
        .block_on(db::queries::get_book_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.author.as_deref(), Some("Новый автор"));
    assert_eq!(d.pages, Some(480));
}

#[test]
fn test_update_manual_cd_preserves_user_scoped_columns() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_cd(
            &pool,
            "Альбом",
            None,
            Some(2013),
            None,
            &CdDetails {
                item_id: String::new(),
                artist: Some("Артист".into()),
                album_type: None,
                label: None,
                catalog_number: None,
                cd_format: None,
                disc_count: None,
                genres: None,
                countries: Some("Франция".into()),
                deezer_id: Some(42),
                rating: Some(8),
                comment: Some("заметка".into()),
            },
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Cd, &item.id, "Альбом");
    form.set_value(Message::FieldArtist, "Новый артист");
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let d = rt
        .block_on(db::queries::get_cd_details(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(d.artist.as_deref(), Some("Новый артист"));
    assert_eq!(d.rating, Some(8));
    assert_eq!(d.deezer_id, Some(42));
    assert_eq!(d.comment.as_deref(), Some("заметка"));
}

// ── update_manual rejects invalid input without changing the record ──

#[test]
fn test_update_manual_rejects_empty_title() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Movie, &item.id, "   ");
    form.set_value(Message::FieldTitle, "   ");
    let err = manual::update_manual(&pool, &rt, &item.id, &form).unwrap_err();
    assert_eq!(err, manual::ManualError::EmptyTitle);

    let got = rt
        .block_on(db::queries::get_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.title, "Начало", "record untouched");
}

#[test]
fn test_update_manual_rejects_invalid_number() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Movie, &item.id, "Начало");
    form.set_value(Message::FieldYear, "не год");
    let err = manual::update_manual(&pool, &rt, &item.id, &form).unwrap_err();
    assert!(matches!(err, manual::ManualError::InvalidNumber { .. }));

    let got = rt
        .block_on(db::queries::get_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.year, Some(2010), "record untouched");
}

#[test]
fn test_update_manual_rejects_missing_cover_and_keeps_record() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();

    let mut form = edit_form(ItemType::Movie, &item.id, "Изменённое имя");
    form.set_value(Message::FieldCoverPath, "/no/such/file.png");
    let err = manual::update_manual(&pool, &rt, &item.id, &form).unwrap_err();
    assert!(matches!(err, manual::ManualError::CoverRead(_)));

    let got = rt
        .block_on(db::queries::get_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.title, "Начало", "record untouched");
}

#[test]
fn test_update_manual_replaces_cover() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();
    rt.block_on(db::queries::save_cover(&pool, &item.id, b"old"))
        .unwrap();

    let img_dir = tempfile::tempdir().unwrap();
    let cover_path = img_dir.path().join("cover.png");
    image::RgbImage::new(2, 2).save(&cover_path).unwrap();

    let mut form = edit_form(ItemType::Movie, &item.id, "Начало");
    form.set_value(Message::FieldCoverPath, cover_path.to_str().unwrap());
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let cover = rt
        .block_on(db::queries::get_cover(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_ne!(cover, b"old", "cover replaced");
}

#[test]
fn test_update_manual_empty_path_keeps_cover() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();
    rt.block_on(db::queries::save_cover(&pool, &item.id, b"keepme"))
        .unwrap();

    let form = edit_form(ItemType::Movie, &item.id, "Начало");
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let cover = rt
        .block_on(db::queries::get_cover(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(cover, b"keepme", "cover kept");
}

// ── duplicate handling excludes the edited record ──

#[test]
fn test_update_manual_without_key_changes_is_not_duplicate() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let item = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();
    rt.block_on(db::queries::update_user_status(&pool, &item.id, "done"))
        .unwrap();
    rt.block_on(db::queries::update_user_rating(&pool, &item.id, Some(9)))
        .unwrap();

    // Same title/year, only the director changes.
    let mut form = edit_form(ItemType::Movie, &item.id, "Начало");
    form.set_value(Message::FieldDirector, "Другой режиссёр");
    manual::update_manual(&pool, &rt, &item.id, &form).unwrap();

    let user = rt
        .block_on(db::queries::get_user_item(&pool, &item.id))
        .unwrap()
        .unwrap();
    assert_eq!(user.status, "done");
    assert_eq!(user.rating, Some(9));
}

#[test]
fn test_update_manual_rejects_collision_with_another_record() {
    let rt = runtime();
    let (pool, _dir) = rt.block_on(common::setup_db());
    let first = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Начало",
            None,
            Some(2010),
            None,
            &movie_details("Нолан"),
        ))
        .unwrap();
    let second = rt
        .block_on(db::queries::create_movie(
            &pool,
            "Матрица",
            None,
            Some(1999),
            None,
            &movie_details("Вачовски"),
        ))
        .unwrap();

    // Rename the second movie to collide with the first.
    let mut form = edit_form(ItemType::Movie, &second.id, "Матрица");
    form.set_value(Message::FieldTitle, "Начало");
    form.set_value(Message::FieldYear, "2010");
    let err = manual::update_manual(&pool, &rt, &second.id, &form).unwrap_err();
    assert!(matches!(err, manual::ManualError::Duplicate { .. }));

    let rows = rt
        .block_on(db::queries::list_items(&pool, Some("movie"), None, None))
        .unwrap();
    assert_eq!(rows.len(), 2, "no extra record");
    let got = rt
        .block_on(db::queries::get_item(&pool, &second.id))
        .unwrap()
        .unwrap();
    assert_eq!(got.title, "Матрица", "record untouched");
    let _ = first;
}

// ── Form UX: description block, footer action, cover note, scrolling ──

use ratatui::{Terminal, backend::TestBackend};

fn draw_sized<F>(w: u16, h: u16, render: F) -> String
where
    F: FnOnce(&mut ratatui::Frame),
{
    let backend = TestBackend::new(w, h);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(render).unwrap();
    common::buffer_to_text(terminal.backend().buffer(), w, h)
}

#[test]
fn test_description_renders_as_wrapped_block() {
    let mut state = edit_state(ItemType::Movie, FormContext::Create);
    let long = "Слово ".repeat(60);
    state
        .manual_form
        .as_mut()
        .unwrap()
        .set_value(Message::FieldDescription, &long);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Описание"), "description label");
    let block_rows = text.lines().filter(|l| l.contains("Слово")).count();
    assert!(block_rows >= 3, "description wraps into a multi-row block");
}

#[test]
fn test_footer_shows_save_action_and_hints() {
    let mut state = edit_state(ItemType::Movie, FormContext::Create);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("Сохранить"), "save action");
    assert!(text.contains("F2"), "save shortcut hint");
    assert!(text.contains("Shift+S"), "secondary save shortcut shown");
    assert!(text.contains("поле"), "navigation hint");
    assert!(!text.contains('💾'), "no emoji in the action bar");
}

#[test]
fn test_picker_and_cover_affordances() {
    let mut state = edit_state(ItemType::Movie, FormContext::Create);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(text.contains("[ <"), "picker shows switch affordance");
    assert!(text.contains("Обзор"), "cover row shows a browse action");
}

#[test]
fn test_cover_note_is_separate_from_field_value() {
    let ctx = FormContext::Edit {
        item_id: "movie-1".into(),
        has_cover: true,
    };
    let mut state = edit_state(ItemType::Movie, ctx);
    let theme = common::make_theme();
    let text = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    let label_line = text
        .lines()
        .find(|l| l.contains("Путь к обложке"))
        .expect("cover field shown");
    assert!(
        !label_line.contains("текущая обложка"),
        "note is not mixed into the field value"
    );
    assert!(
        text.contains("текущая обложка"),
        "note shown as its own line"
    );
}

#[test]
fn test_long_single_line_scrolls_to_keep_caret_visible() {
    let mut state = edit_state(ItemType::Movie, FormContext::Create);
    {
        let form = state.manual_form.as_mut().unwrap();
        form.set_value(Message::FieldTitle, &"x".repeat(300));
        let title = form.field_index(Message::FieldTitle).unwrap();
        form.active = title;
        form.begin_edit();
    }
    let theme = common::make_theme();
    let _ = common::draw(|f| item_form::render(f, &mut state, &theme, f.area()));
    assert!(
        state.manual_form.as_ref().unwrap().scroll_col > 0,
        "horizontal window follows the caret"
    );
}

#[test]
fn test_body_scrolls_to_keep_active_field_visible() {
    let mut state = edit_state(ItemType::Movie, FormContext::Create);
    let cover = state
        .manual_form
        .as_ref()
        .unwrap()
        .field_index(Message::FieldCoverPath)
        .unwrap();
    state.manual_form.as_mut().unwrap().active = cover;
    let theme = common::make_theme();
    let text = draw_sized(60, 10, |f| {
        item_form::render(f, &mut state, &theme, f.area())
    });
    assert!(
        text.contains("Путь к обложке"),
        "active field scrolled into view"
    );
    assert!(text.contains("Сохранить"), "save action stays pinned");
    assert!(text.contains("▲▼"), "hidden-fields indicator shown");
}
