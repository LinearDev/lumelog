//! Fields attached at the call site.

use lumelog::{info, warn, ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel};

mod common;

#[test]
fn test_call_site_fields_reach_the_record() {
    let dir = "test_record_fields_logs";
    let _logs = common::TempLogDir::new(dir);

    // A global provider is also registered, to pin down what wins.
    lumelog::set_context_provider(Box::new(|| {
        vec![
            ("trace_id".to_string(), "4bf92f35".to_string()),
            ("source".to_string(), "provider".to_string()),
        ]
    }))
    .expect("no provider registered yet");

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

    info!("order created"; order_id = 42, user_id = "u-7");
    info!("user {} paid {}", "u-7", 1500; order_id = 42);
    warn!("cache miss"; source = "record");

    let path = format!("{}/{}.log", dir, chrono::Utc::now().format("%Y-%m-%d"));
    let content = std::fs::read_to_string(&path).expect("log file should exist");
    let lines: Vec<&str> = content.lines().collect();

    // Numbers and strings alike are written through Display.
    assert!(lines[0].contains(r#""order_id":"42""#), "{}", lines[0]);
    assert!(lines[0].contains(r#""user_id":"u-7""#), "{}", lines[0]);
    // The provider still contributes what the call site did not say.
    assert!(lines[0].contains(r#""trace_id":"4bf92f35""#), "{}", lines[0]);

    // Fields work alongside format arguments.
    assert!(lines[1].contains(r#""message":"user u-7 paid 1500""#), "{}", lines[1]);
    assert!(lines[1].contains(r#""order_id":"42""#), "{}", lines[1]);

    // The call site wins over the provider on the same key.
    assert!(lines[2].contains(r#""source":"record""#), "{}", lines[2]);
    assert!(!lines[2].contains(r#""source":"provider""#), "{}", lines[2]);
    // warn! keeps its call site too.
    assert!(lines[2].contains(r#""file":"tests/record_fields.rs""#), "{}", lines[2]);
}
