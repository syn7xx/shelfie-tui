use flexi_logger::{Age, Cleanup, Criterion, FileSpec, Logger, Naming};

/// Where log files live, relative to the app data directory (`~/.shelfie-tui/`).
pub const LOGS_DIR: &str = "logs";

/// One rotation trigger: 1 MiB.
const MAX_LOG_SIZE: u64 = 1024 * 1024;

/// Install file logging into `data_dir/logs` and return the handle that keeps
/// it alive for the lifetime of the process.
///
/// - Level filter comes from `RUST_LOG` (falls back to `info`).
/// - Rotates daily **or** once a file reaches 1 MiB (whichever comes first).
/// - Keeps the 7 most recent log files, deleting older ones automatically.
pub fn init(data_dir: &str) -> Result<flexi_logger::LoggerHandle, Box<dyn std::error::Error>> {
    let logs_dir = format!("{}/{}", data_dir, LOGS_DIR);
    std::fs::create_dir_all(&logs_dir)?;

    Ok(Logger::try_with_env_or_str("info")?
        .log_to_file(FileSpec::default().directory(&logs_dir).basename("shelfie"))
        .rotate(
            Criterion::AgeOrSize(Age::Day, MAX_LOG_SIZE),
            Naming::Timestamps,
            Cleanup::KeepLogFiles(7),
        )
        .format_for_files(flexi_logger::detailed_format)
        .start()?)
}
