//! Retention: old log files are swept, current ones are kept.
//!
//! Lives in its own test binary on purpose. `CONFIG` can only be set once per
//! process, so a test that needs its own configuration cannot share a binary
//! with the others.

use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

use lumelog::{ConfigBuilder, FileLoggerBuilder, FileLoggerCleanUpPolicy, LogLevel, info};

mod common;

/// Backdates a file so the sweep sees it as old.
fn write_aged_file(path: &str, age: Duration) {
    let file = File::create(path).expect("file should be created");
    file.set_modified(SystemTime::now() - age)
        .expect("modification time should be set");
}

#[test]
fn test_daily_policy_removes_yesterdays_file_and_keeps_todays() {
    let dir = "test_retention_logs";
    let _logs = common::TempLogDir::new(dir);
    fs::create_dir_all(dir).expect("directory should be created");

    let stale = format!("{}/2020-01-01.log", dir);
    let fresh = format!("{}/2020-01-02.log", dir);
    write_aged_file(&stale, Duration::from_secs(3 * 86400));
    write_aged_file(&fresh, Duration::from_secs(60));

    let file_logger = FileLoggerBuilder::new()
        .enabled(true)
        .dir_path(dir)
        .retention(FileLoggerCleanUpPolicy::DAILY);

    ConfigBuilder::new()
        .level(LogLevel::INFO)
        .console(false)
        .file_logger(file_logger)
        .build()
        .expect("logging should initialize");

    info!("a line that triggers the sweep");

    assert!(
        !Path::new(&stale).exists(),
        "a file older than the retention period must be removed"
    );
    assert!(
        Path::new(&fresh).exists(),
        "a file inside the retention period must be kept"
    );

    let today = format!("{}/{}.log", dir, chrono::Utc::now().format("%Y-%m-%d"));
    assert!(
        Path::new(&today).exists(),
        "the line must still have been written"
    );
}
