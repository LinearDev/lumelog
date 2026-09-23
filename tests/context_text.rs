//! Context pairs are appended to the text line, logfmt style.

use lumelog::{info, ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel};

mod common;

#[test]
fn test_context_pairs_are_appended_to_the_text_line() {
    let dir = "test_context_text_logs";
    let _logs = common::TempLogDir::new(dir);

    lumelog::set_context_provider(Box::new(|| {
        vec![("trace_id".to_string(), "4bf92f35".to_string())]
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

    info!("request finished");

    let path = format!("{}/{}.log", dir, chrono::Utc::now().format("%Y-%m-%d"));
    let content = std::fs::read_to_string(&path).expect("log file should exist");
    let line = content.lines().next().expect("one record should be written");

    assert!(
        line.ends_with("request finished trace_id=4bf92f35"),
        "the pair belongs after the message: {line}"
    );
}
