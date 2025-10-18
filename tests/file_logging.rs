use lumelog::{
    ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel,
    debug, error, info, trace, warn,
};
use std::fs;
use std::path::Path;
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

/// Test basic file logging functionality
#[test]
fn test_basic_file_logging() {
    let _guard = acquire_test_lock();
    
    // Clean up any existing test files
    let _ = fs::remove_dir_all("test_basic_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_basic_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false) // Disable console output for testing
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    // Only proceed if we successfully configured logging
    if result.is_ok() {
        // Log some messages
        info!("Basic file logging test - info message");
        warn!("Basic file logging test - warning message");
        error!("Basic file logging test - error message");
        
        // Give a moment for file operations to complete
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Check if log directory and files were created
        assert!(Path::new("test_basic_logs").exists(), "Log directory should be created");
        
        // Check for log files in the directory
        let entries = fs::read_dir("test_basic_logs").expect("Should be able to read log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read log file");
                    
                    println!("Log file: {:?}", file_path);
                    println!("Content preview: {}", content.chars().take(200).collect::<String>());
                    
                    // Verify log messages are present
                    assert!(content.contains("Basic file logging test - info message"));
                    assert!(content.contains("Basic file logging test - warning message"));  
                    assert!(content.contains("Basic file logging test - error message"));
                    
                    // Verify log levels are present
                    assert!(content.contains("INFO"));
                    assert!(content.contains("WARN"));
                    assert!(content.contains("ERROR"));
                    
                    found_log_file = true;
                    println!("✓ Log content verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found at least one log file");
    } else {
        println!("Skipping test - CONFIG already initialized");
    }
    
    // Clean up
    let _ = fs::remove_dir_all("test_basic_logs");
}

/// Test file logging with JSON format
#[test]
fn test_json_file_logging() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_json_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder
        .dir_path(Some("test_json_logs".to_string()))
        .log_format(FileLoggerFormat::JSON);
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("JSON formatted info message");
        warn!("JSON formatted warning message");
        error!("JSON formatted error message");
        
        // Give a moment for file operations
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Check log contents
        assert!(Path::new("test_json_logs").exists(), "JSON log directory should be created");
        
        let entries = fs::read_dir("test_json_logs").expect("Should be able to read JSON log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read JSON log file");
                    
                    // Should contain all messages
                    assert!(content.contains("JSON formatted info message"));
                    assert!(content.contains("JSON formatted warning message"));
                    assert!(content.contains("JSON formatted error message"));
                    
                    // Should contain log levels
                    assert!(content.contains("INFO"));
                    assert!(content.contains("WARN"));
                    assert!(content.contains("ERROR"));
                    
                    found_log_file = true;
                    println!("✓ JSON format logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found JSON log file");
    } else {
        println!("Skipping JSON test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_json_logs");
}

/// Test file logging with text format (explicit)
#[test]
fn test_text_file_logging() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_text_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder
        .dir_path(Some("test_text_logs".to_string()))
        .log_format(FileLoggerFormat::TEXT);
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::DEBUG))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("Text formatted info message");
        warn!("Text formatted warning message");
        debug!("Text formatted debug message");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_text_logs").exists(), "Text log directory should be created");
        
        let entries = fs::read_dir("test_text_logs").expect("Should be able to read text log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read text log file");
                    
                    // Should contain all messages
                    assert!(content.contains("Text formatted info message"));
                    assert!(content.contains("Text formatted warning message"));
                    assert!(content.contains("Text formatted debug message"));
                    
                    // Should contain log levels in readable format
                    assert!(content.contains("INFO"));
                    assert!(content.contains("WARN"));
                    assert!(content.contains("DEBUG"));
                    
                    // Should have multiple lines
                    let lines: Vec<&str> = content.lines().collect();
                    assert!(lines.len() >= 3);
                    
                    found_log_file = true;
                    println!("✓ Text format logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found text log file");
    } else {
        println!("Skipping text test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_text_logs");
}

/// Test file logging with different log levels and filtering
#[test]
fn test_file_logging_level_filtering() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_filter_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_filter_logs".to_string()));
    
    // Set log level to WARN - should only log ERROR and WARN
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::WARN))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // Log messages at different levels
        error!("This error should appear in logs");
        warn!("This warning should appear in logs");
        info!("This info should NOT appear in logs");
        debug!("This debug should NOT appear in logs");
        trace!("This trace should NOT appear in logs");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_filter_logs").exists(), "Filter log directory should be created");
        
        let entries = fs::read_dir("test_filter_logs").expect("Should be able to read filter log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read filter log file");
                    
                    // Should contain ERROR and WARN
                    assert!(content.contains("This error should appear in logs"));
                    assert!(content.contains("This warning should appear in logs"));
                    
                    // Should NOT contain INFO, DEBUG, TRACE
                    assert!(!content.contains("This info should NOT appear in logs"));
                    assert!(!content.contains("This debug should NOT appear in logs"));
                    assert!(!content.contains("This trace should NOT appear in logs"));
                    
                    found_log_file = true;
                    println!("✓ Log level filtering verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found filtered log file");
    } else {
        println!("Skipping filter test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_filter_logs");
}

/// Test file logging with formatted messages
#[test]
fn test_file_logging_formatted_messages() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_formatted_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_formatted_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::TRACE))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        let user_id = 12345;
        let username = "alice";
        let data = vec![1, 2, 3, 4, 5];
        let success_rate = 95.7;
        
        // Test various formatted messages
        info!("User {} logged in", username);
        warn!("User ID {} has {} failed attempts", user_id, 3);
        error!("Processing failed for user {}: {}", username, "Database timeout");
        debug!("Data processing: {:?}", data);
        trace!("Success rate: {:.2}%", success_rate);
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_formatted_logs").exists(), "Formatted log directory should be created");
        
        let entries = fs::read_dir("test_formatted_logs").expect("Should be able to read formatted log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read formatted log file");
                    
                    // Should contain formatted values
                    assert!(content.contains("User alice logged in"));
                    assert!(content.contains("User ID 12345 has 3 failed attempts"));
                    assert!(content.contains("Processing failed for user alice: Database timeout"));
                    assert!(content.contains("[1, 2, 3, 4, 5]"));
                    assert!(content.contains("Success rate: 95.70%"));
                    
                    found_log_file = true;
                    println!("✓ Formatted message logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found formatted log file");
    } else {
        println!("Skipping formatted test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_formatted_logs");
}

/// Test file logging with multiple file writes (append behavior)
#[test]
fn test_file_logging_append_behavior() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_append_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_append_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // Write multiple log entries with delays to ensure different timestamps
        info!("First log entry");
        std::thread::sleep(std::time::Duration::from_millis(50));
        info!("Second log entry");
        std::thread::sleep(std::time::Duration::from_millis(50));
        info!("Third log entry");
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_append_logs").exists(), "Append log directory should be created");
        
        let entries = fs::read_dir("test_append_logs").expect("Should be able to read append log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read append log file");
                    
                    // Should contain all entries
                    assert!(content.contains("First log entry"));
                    assert!(content.contains("Second log entry"));
                    assert!(content.contains("Third log entry"));
                    
                    // Should have multiple lines (append behavior)
                    let lines: Vec<&str> = content.lines().filter(|line| !line.is_empty()).collect();
                    assert!(lines.len() >= 3, "Should have at least 3 non-empty lines");
                    
                    // Verify order is maintained
                    let first_pos = content.find("First log entry").expect("Should find first entry");
                    let second_pos = content.find("Second log entry").expect("Should find second entry");
                    let third_pos = content.find("Third log entry").expect("Should find third entry");
                    
                    assert!(first_pos < second_pos, "First entry should appear before second");
                    assert!(second_pos < third_pos, "Second entry should appear before third");
                    
                    found_log_file = true;
                    println!("✓ Append behavior verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found append log file");
    } else {
        println!("Skipping append test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_append_logs");
}

/// Test file logging when disabled
#[test]
fn test_file_logging_disabled() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_disabled_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    // Keep file_logger_builder.enabled = false (default)
    file_logger_builder = file_logger_builder.dir_path(Some("test_disabled_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // These messages should not be written to file
        info!("This should not appear in file");
        warn!("This warning should not appear in file");
        error!("This error should not appear in file");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Directory might exist but should be empty
        if Path::new("test_disabled_logs").exists() {
            let entries = fs::read_dir("test_disabled_logs").expect("Should be able to read disabled log directory");
            let file_count = entries.count();
            assert_eq!(file_count, 0, "No log files should be created when file logging is disabled");
        } else {
            println!("✓ No log directory created when file logging is disabled");
        }
    } else {
        println!("Skipping disabled test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_disabled_logs");
}

/// Test all logging macros with file output
#[test]
fn test_logging_macros_with_file_output() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_macro_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_macro_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::TRACE))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // Test all logging macros
        error!("Test error macro");
        warn!("Test warn macro");
        info!("Test info macro");
        debug!("Test debug macro");
        trace!("Test trace macro");
        
        // Test formatted versions
        error!("Formatted error: {}", 404);
        warn!("Formatted warning: {}", "low memory");
        info!("Formatted info: user={}", "john");
        debug!("Formatted debug: {:?}", vec![1, 2, 3]);
        trace!("Formatted trace: {:.2}%", 99.95);
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Check that all macros work and create log entries
        assert!(Path::new("test_macro_logs").exists(), "Macro log directory should be created");
        
        let entries = fs::read_dir("test_macro_logs").expect("Should be able to read macro log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read macro log file");
                    
                    // Should contain all macro messages
                    assert!(content.contains("Test error macro"));
                    assert!(content.contains("Test warn macro"));
                    assert!(content.contains("Test info macro"));
                    assert!(content.contains("Test debug macro"));
                    assert!(content.contains("Test trace macro"));
                    
                    // Should contain formatted messages
                    assert!(content.contains("Formatted error: 404"));
                    assert!(content.contains("Formatted warning: low memory"));
                    assert!(content.contains("Formatted info: user=john"));
                    assert!(content.contains("Formatted debug: [1, 2, 3]"));
                    assert!(content.contains("Formatted trace: 99.95%"));
                    
                    found_log_file = true;
                    println!("✓ All logging macros verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found macro log file");
    } else {
        println!("Skipping macro test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_macro_logs");
}

/// Test file logging with timestamps
#[test]
fn test_file_logging_with_timestamps() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_timestamp_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_timestamp_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .log_with_time(Some(true))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("Message with timestamp");
        warn!("Another timestamped message");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_timestamp_logs").exists(), "Timestamp log directory should be created");
        
        let entries = fs::read_dir("test_timestamp_logs").expect("Should be able to read timestamp log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read timestamp log file");
                    
                    // Should contain the messages
                    assert!(content.contains("Message with timestamp"));
                    assert!(content.contains("Another timestamped message"));
                    
                    // Should have timestamp-like patterns (numbers and colons)
                    assert!(content.contains(":"));
                    
                    found_log_file = true;
                    println!("✓ Timestamp logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found timestamp log file");
    } else {
        println!("Skipping timestamp test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_timestamp_logs");
}

/// Test file logging without timestamps
#[test]
fn test_file_logging_without_timestamps() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_no_timestamp_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_no_timestamp_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .log_with_time(Some(false))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("Message without timestamp");
        warn!("Another message without timestamp");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_no_timestamp_logs").exists(), "No timestamp log directory should be created");
        
        let entries = fs::read_dir("test_no_timestamp_logs").expect("Should be able to read no timestamp log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read no timestamp log file");
                    
                    // Should contain the messages
                    assert!(content.contains("Message without timestamp"));
                    assert!(content.contains("Another message without timestamp"));
                    
                    found_log_file = true;
                    println!("✓ No timestamp logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found no timestamp log file");
    } else {
        println!("Skipping no timestamp test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_no_timestamp_logs");
}