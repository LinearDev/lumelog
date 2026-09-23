//! Context pairs become top-level fields of the JSON record.

use lumelog::{info, ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel};

mod common;

#[test]
fn test_context_pairs_become_top_level_json_fields() {
    let dir = "test_context_json_logs";
    let _logs = common::TempLogDir::new(dir);

    lumelog::set_context_provider(Box::new(|| {
        vec![
            (
                "trace_id".to_string(),
                "4bf92f3577b34da6a3ce929d0e0e4736".to_string(),
            ),
            ("request_id".to_string(), "7f3c".to_string()),
            // The formatter writes `level` itself; a provider must not be able
            // to shadow it and make the object ambiguous.
            ("level".to_string(), "HACKED".to_string()),
        ]
    }))
    .expect("no provider registered yet");

    let file_logger = FileLoggerBuilder::new()
        .enabled(true)
        .dir_path(dir.to_string())
        .format(FileLoggerFormat::JSON);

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
        line.contains(r#""trace_id":"4bf92f3577b34da6a3ce929d0e0e4736""#),
        "trace_id should be a field of its own: {line}"
    );
    assert!(
        line.contains(r#""request_id":"7f3c""#),
        "every pair should be written: {line}"
    );
    assert!(
        !line.contains("HACKED"),
        "a reserved key must be skipped: {line}"
    );
    assert_eq!(
        line.matches(r#""level""#).count(),
        1,
        "level must appear exactly once: {line}"
    );
}
