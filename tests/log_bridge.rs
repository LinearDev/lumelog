//! Records written through the `log` facade end up in lumelog.

#![cfg(feature = "log")]

use lumelog::{ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel};

mod common;

#[test]
fn test_records_from_the_log_facade_are_captured() {
    let dir = "test_log_bridge_logs";
    let _logs = common::TempLogDir::new(dir);

    let file_logger = FileLoggerBuilder::new()
        .enabled(true)
        .dir_path(dir)
        .format(FileLoggerFormat::JSON);

    ConfigBuilder::new()
        .level(LogLevel::INFO)
        .console(false)
        .file_logger(file_logger)
        .build()
        .expect("logging should initialize");

    lumelog::capture_log_crate().expect("no other logger installed");

    // This is what a dependency would call.
    log::warn!("connection pool is saturated");
    log::info!("retrying in {} ms", 250);
    // Below the configured level: must not reach the file.
    log::debug!("noisy internal detail");

    let path = format!("{}/{}.log", dir, chrono::Utc::now().format("%Y-%m-%d"));
    let content = std::fs::read_to_string(&path).expect("log file should exist");
    let lines: Vec<&str> = content.lines().collect();

    assert_eq!(lines.len(), 2, "the debug record should have been dropped: {lines:?}");
    assert!(lines[0].contains(r#""level":"WARN""#), "{}", lines[0]);
    assert!(lines[0].contains(r#""message":"connection pool is saturated""#), "{}", lines[0]);
    // The call site travels with the record, pointing at the emitting crate.
    assert!(lines[0].contains(r#""file":"tests/log_bridge.rs""#), "{}", lines[0]);
    assert!(lines[1].contains(r#""message":"retrying in 250 ms""#), "{}", lines[1]);
}
