//! A provider that logs must not send the crate into infinite recursion.

use lumelog::{info, ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel};

mod common;

#[test]
fn test_a_provider_that_logs_does_not_recurse() {
    let dir = "test_context_recursion_logs";
    let _logs = common::TempLogDir::new(dir);

    lumelog::set_context_provider(Box::new(|| {
        // Asking for context while building a record used to ask for context
        // again, and again, until the stack ran out.
        info!("from inside the provider");

        vec![("depth".to_string(), "1".to_string())]
    }))
    .expect("no provider registered yet");

    let file_logger = FileLoggerBuilder::new()
        .enabled(true)
        .dir_path(dir.to_string())
        .format(FileLoggerFormat::TEXT);

    ConfigBuilder::new()
        .level(LogLevel::INFO)
        .console(false)
        .file_logger(file_logger)
        .build()
        .expect("logging should initialize");

    info!("outer record");

    let path = format!("{}/{}.log", dir, chrono::Utc::now().format("%Y-%m-%d"));
    let content = std::fs::read_to_string(&path).expect("log file should exist");
    let lines: Vec<&str> = content.lines().collect();

    assert_eq!(lines.len(), 2, "exactly two records expected: {lines:?}");

    // The inner record is written first: the provider runs while the outer one
    // is still being formatted.
    assert!(lines[0].ends_with("from inside the provider"));
    assert!(
        !lines[0].contains("depth="),
        "the inner record gets no context — that is what breaks the cycle: {}",
        lines[0]
    );
    assert!(lines[1].ends_with("outer record depth=1"));
}
