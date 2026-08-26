use shelfie_tui::logging;

#[test]
fn writes_events_to_log_file() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_str().unwrap();

    // Keep the handle alive so the logger stays installed for the assertion.
    let _logger = logging::init(data_dir).unwrap();
    log::info!("hello from logging test");

    let logs_dir = std::path::Path::new(data_dir).join(logging::LOGS_DIR);
    let mut content = String::new();
    for entry in std::fs::read_dir(&logs_dir).unwrap() {
        let path = entry.unwrap().path();
        content.push_str(&std::fs::read_to_string(path).unwrap());
    }

    assert!(content.contains("hello from logging test"));
}
