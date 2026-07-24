use std::path::PathBuf;

/// Returns the path to the compiled shelfie-tui binary.
///
/// Set `SHELFIE_BIN` env var to override, or ensure `cargo build` was run first.
pub fn shelfie_bin() -> String {
    if let Ok(bin) = std::env::var("SHELFIE_BIN") {
        return bin;
    }
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let manifest = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest)
        .join("target")
        .join(profile)
        .join("shelfie-tui")
        .to_string_lossy()
        .to_string()
}

/// Create a temporary directory with a unique DB path for isolated tests.
pub fn temp_db_dir() -> (tempfile::TempDir, String) {
    let dir = tempfile::TempDir::new().expect("failed to create temp dir");
    let db_path = dir.path().join("test.db").to_string_lossy().to_string();
    (dir, db_path)
}
