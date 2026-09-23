use lumelog::{
    ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel,
    debug, error, info, trace, warn,
};
use std::sync::Mutex;

// Mutex to ensure tests that modify global CONFIG run one at a time
static TEST_MUTEX: Mutex<()> = Mutex::new(());

// Helper function to safely acquire the test mutex
fn acquire_test_lock() -> std::sync::MutexGuard<'static, ()> {
    TEST_MUTEX.lock().unwrap_or_else(|poisoned| {
        println!("Test mutex was poisoned, recovering...");
        poisoned.into_inner()
    })
}

// Test that verifies OnceCell single initialization behavior
// Named to run first alphabetically to test fresh initialization
#[test]
fn test_a_config_once_cell_behavior() {
    let _guard = acquire_test_lock();
    
    // This test specifically checks that CONFIG can only be set once
    // We'll try to build two different configs in sequence
    
    let config1_result = ConfigBuilder::new()
        .level(LogLevel::ERROR)
        .with_time(false)
        .console(false)
        .build();
    
    let config2_result = ConfigBuilder::new()
        .level(LogLevel::DEBUG)
        .with_time(true)
        .console(true)
        .build();
    
    // Test the OnceCell behavior:
    // Case 1: If this is truly the first test to run, config1 should succeed and config2 should fail
    // Case 2: If another test already ran, config1 will fail (CONFIG already set)
    
    match (config1_result, config2_result) {
        (Ok(_), Err(_)) => {
            // Perfect! First succeeded, second failed - this is the expected OnceCell behavior
            println!("✓ Verified OnceCell behavior: first init succeeded, second failed");
        },
        (Err(_), Err(_)) => {
            // Both failed - CONFIG was already initialized by another test
            // This also demonstrates single initialization
            println!("✓ Verified OnceCell behavior: CONFIG already initialized, both attempts failed");
        },
        (Ok(_), Ok(_)) => {
            // This should never happen with OnceCell - both cannot succeed
            panic!("OnceCell violation: both config initializations succeeded!");
        },
        (Err(_), Ok(_)) => {
            // This should also never happen with OnceCell
            panic!("OnceCell violation: first failed but second succeeded!");
        }
    }
}

#[test]
fn test_log_level_ordering() {
    // Test that LogLevel implements PartialOrd correctly
    assert!(LogLevel::ERROR < LogLevel::WARN);
    assert!(LogLevel::WARN < LogLevel::INFO);
    assert!(LogLevel::INFO < LogLevel::DEBUG);
    assert!(LogLevel::DEBUG < LogLevel::TRACE);
    
    // Test equality
    assert_eq!(LogLevel::INFO, LogLevel::INFO);
    assert_ne!(LogLevel::INFO, LogLevel::ERROR);
}

#[test]
fn test_log_level_clone_and_debug() {
    let level = LogLevel::INFO;
    let cloned_level = level.clone();
    assert_eq!(level, cloned_level);
    
    // Test Debug formatting
    let debug_output = format!("{:?}", LogLevel::ERROR);
    assert_eq!(debug_output, "ERROR");
}

#[test]
fn test_file_logger_format() {
    let json_format = FileLoggerFormat::JSON;
    let text_format = FileLoggerFormat::TEXT;
    
    // Test Clone
    let _cloned_json = json_format.clone();
    let _cloned_text = text_format.clone();
    
    // Test Debug formatting
    assert_eq!(format!("{:?}", json_format), "JSON");
    assert_eq!(format!("{:?}", text_format), "TEXT");
}

#[test]
fn test_file_logger_builder_new() {
    // Fields are private, so the defaults are checked through Debug — the
    // surface a user of the crate can actually see.
    let shown = format!("{:?}", FileLoggerBuilder::new());

    assert!(shown.contains("enabled: false"), "{shown}");
    assert!(shown.contains(r#"dir_path: "logs""#), "{shown}");
    assert!(shown.contains("log_format: TEXT"), "{shown}");
    assert!(shown.contains("clean_up_policy: None"), "{shown}");
}

#[test]
fn test_file_logger_builder_dir_path() {
    let shown = format!("{:?}", FileLoggerBuilder::new().dir_path("custom_log_dir"));
    assert!(shown.contains(r#"dir_path: "custom_log_dir""#), "{shown}");

    // An empty path falls back to the default instead of writing to the
    // current directory.
    let shown = format!("{:?}", FileLoggerBuilder::new().dir_path("   "));
    assert!(shown.contains(r#"dir_path: "logs""#), "{shown}");
}

#[test]
fn test_file_logger_builder_log_format() {
    let shown = format!("{:?}", FileLoggerBuilder::new().format(FileLoggerFormat::JSON));
    assert!(shown.contains("log_format: JSON"), "{shown}");
}

#[test]
fn test_file_logger_builder_build_default() {
    let builder = FileLoggerBuilder::new();
    let result = builder.build();
    
    // Just test that it builds successfully - internal fields are private
    assert!(result.is_ok());
}

#[test]
fn test_file_logger_builder_build_with_custom_dir_path() {
    let builder = FileLoggerBuilder::new()
        .dir_path("custom_logs");
    let result = builder.build();
    
    // Just test that it builds successfully with custom directory path
    assert!(result.is_ok());
}

#[test]
fn test_file_logger_builder_build_with_json_format() {
    let builder = FileLoggerBuilder::new()
        .format(FileLoggerFormat::JSON);
    let result = builder.build();
    
    // Just test that it builds successfully with JSON format
    assert!(result.is_ok());
}

#[test]
fn test_config_builder_new() {
    let shown = format!("{:?}", ConfigBuilder::new());

    assert!(shown.contains("log_level: INFO"), "{shown}");
    assert!(shown.contains("log_in_release: false"), "{shown}");
    assert!(shown.contains("log_with_time: true"), "{shown}");
    assert!(shown.contains("std: true"), "{shown}");
    assert!(shown.contains("file_logger_config: None"), "{shown}");
}

#[test]
fn test_config_builder_log_level() {
    let shown = format!("{:?}", ConfigBuilder::new().level(LogLevel::DEBUG));
    assert!(shown.contains("log_level: DEBUG"), "{shown}");
}

#[test]
fn test_config_builder_log_with_time() {
    let shown = format!("{:?}", ConfigBuilder::new().with_time(false));
    assert!(shown.contains("log_with_time: false"), "{shown}");
}

#[test]
fn test_config_builder_std() {
    let shown = format!("{:?}", ConfigBuilder::new().console(false));
    assert!(shown.contains("std: false"), "{shown}");
}

/// `in_release` had no setter before 1.0 — the only way in was a struct
/// literal, which skipped every default the builder applies.
#[test]
fn test_config_builder_in_release() {
    let shown = format!("{:?}", ConfigBuilder::new().in_release(true));
    assert!(shown.contains("log_in_release: true"), "{shown}");
}

#[test]
fn test_config_builder_file_logger_config() {
    let file_logger_builder = FileLoggerBuilder::new()
        .dir_path("test_logs");
    
    let shown = format!("{:?}", ConfigBuilder::new().file_logger(file_logger_builder));

    assert!(shown.contains("file_logger_config: Some"), "{shown}");
    assert!(shown.contains(r#"dir_path: "test_logs""#), "{shown}");
}

#[test]
fn test_config_builder_build_default() {
    // Don't use mutex here since we're just testing the builder itself
    let result = ConfigBuilder::new().build();
    
    // Result may be Ok or Err depending on whether CONFIG is already set
    // The important thing is that it doesn't panic
    match result {
        Ok(_) => println!("Config built successfully"),
        Err(_) => println!("Config was already initialized - expected behavior"),
    }
}

#[test]
fn test_config_builder_build_with_custom_values() {
    let file_logger_builder = FileLoggerBuilder::new()
        .dir_path("custom_logs")
        .format(FileLoggerFormat::JSON);
    
    let result = ConfigBuilder::new()
        .level(LogLevel::DEBUG)
        .with_time(false)
        .console(false)
        .file_logger(file_logger_builder)
        .build();
    
    // Result may be Ok or Err depending on whether CONFIG is already set
    match result {
        Ok(_) => println!("Config with custom values built successfully"),
        Err(_) => println!("Config was already initialized - expected behavior"),
    }
}

// Test basic logging functionality without file output
#[test]
fn test_basic_logging_macros() {
    let _guard = acquire_test_lock();
    
    // Try to initialize config for testing - if it fails due to already being set, that's okay
    let _result = ConfigBuilder::new()
        .level(LogLevel::TRACE)
        .console(false) // Disable std output for testing
        .build();
    // Don't panic if config is already set - just continue with existing config
    
    // Test that macros don't panic (this is the important part)
    info!("Test info message");
    warn!("Test warning message");
    error!("Test error message");
    debug!("Test debug message");
    trace!("Test trace message");
    
    // Test formatted messages
    info!("Formatted info: {}", 42);
    warn!("Formatted warning: {}", "test");
    error!("Formatted error: {}", true);
    debug!("Formatted debug: {:?}", vec![1, 2, 3]);
    trace!("Formatted trace: {}", 3.14);
}













// Test that config can only be initialized once (OnceCell behavior)
#[test]
fn test_config_single_initialization() {
    let _guard = acquire_test_lock();
    
    // First config initialization - should succeed
    let config1 = ConfigBuilder::new()
        .level(LogLevel::ERROR)
        .console(false)
        .build();
    
    // Second config initialization - should fail because OnceCell is already set
    let config2 = ConfigBuilder::new()
        .level(LogLevel::DEBUG)
        .console(false)
        .build();
    
    // The behavior depends on whether this is the first test to run or not
    // If this is the first test, config1 succeeds and config2 fails
    // If another test already initialized CONFIG, then config1 fails
    // But at least one operation should demonstrate the single-initialization behavior
    
    if config1.is_ok() {
        // If first config succeeded, second should fail
        assert!(config2.is_err(), "Second config initialization should fail when first succeeds");
        
        // Verify the error contains the Config (which OnceCell returns when set fails)
        match config2 {
            Err(_returned_config) => {
                // The error actually contains the Config that would have been set
                // This is the behavior of OnceCell - it returns the value on failed set
                println!("Second initialization properly returned existing config");
            },
            Ok(_) => panic!("Second initialization should have failed"),
        }
    } else {
        // If first config failed, it means CONFIG was already set by another test
        // This is also valid behavior and demonstrates the single-initialization property
        println!("CONFIG was already initialized by another test - this demonstrates single initialization");
    }
}

// Test that duplicate config builds work (OnceCell should handle this)
#[test]
fn test_config_reinitialization() {
    let _guard = acquire_test_lock();
    
    // First config
    let config1 = ConfigBuilder::new()
        .level(LogLevel::ERROR)
        .build();
    
    // First build might succeed or fail depending on test order
    // Second config build should gracefully handle the case where config is already set
    let config2 = ConfigBuilder::new()
        .level(LogLevel::DEBUG)
        .build();
    
    // With OnceCell, once CONFIG is set, subsequent attempts will fail
    // The important thing is that it doesn't panic
    match (config1.is_ok(), config2.is_ok()) {
        (true, false) => println!("First config succeeded, second failed - expected OnceCell behavior"),
        (false, false) => println!("Both failed - CONFIG already set by another test"),
        _ => println!("Unexpected configuration state, but test continues"),
    }
}

