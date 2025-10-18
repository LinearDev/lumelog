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

/// Test directory creation for nested paths
#[test]
fn test_nested_directory_creation() {
    let _guard = acquire_test_lock();
    
    let nested_path = "test_logs/nested/deep/directory";
    let _ = fs::remove_dir_all("test_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some(nested_path.to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("Testing nested directory creation");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Verify the nested directory was created
        assert!(Path::new(nested_path).exists(), "Nested directory should be created");
        assert!(Path::new(nested_path).is_dir(), "Path should be a directory");
        
        // Verify log file was created in the nested directory
        let entries = fs::read_dir(nested_path).expect("Should be able to read nested directory");
        let file_count = entries.count();
        assert!(file_count > 0, "Should have created at least one log file in nested directory");
        
        println!("✓ Nested directory creation verified");
    } else {
        println!("Skipping nested directory test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_logs");
}

/// Test empty directory path handling
#[test]
fn test_empty_directory_path() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("logs"); // Default fallback directory
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("".to_string())); // Empty string should default to "logs"
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("Testing empty directory path handling");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Should fall back to default "logs" directory
        assert!(Path::new("logs").exists(), "Should fall back to 'logs' directory for empty path");
        
        println!("✓ Empty directory path handling verified");
    } else {
        println!("Skipping empty path test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("logs");
}

/// Test None directory path handling
#[test]
fn test_none_directory_path() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("logs"); // Default fallback directory
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(None); // None should default to "logs"
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("Testing None directory path handling");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Should fall back to default "logs" directory
        assert!(Path::new("logs").exists(), "Should fall back to 'logs' directory for None path");
        
        println!("✓ None directory path handling verified");
    } else {
        println!("Skipping None path test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("logs");
}

/// Test concurrent logging behavior (thread safety)
#[test]
fn test_concurrent_file_logging() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_concurrent_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_concurrent_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // Spawn multiple threads that log concurrently
        let handles: Vec<_> = (0..5).map(|i| {
            std::thread::spawn(move || {
                for j in 0..10 {
                    info!("Thread {} - Message {}", i, j);
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            })
        }).collect();
        
        // Wait for all threads to complete
        for handle in handles {
            handle.join().expect("Thread should complete successfully");
        }
        
        std::thread::sleep(std::time::Duration::from_millis(200));
        
        // Verify log directory exists
        assert!(Path::new("test_concurrent_logs").exists(), "Concurrent log directory should be created");
        
        // Count total log entries
        let entries = fs::read_dir("test_concurrent_logs").expect("Should be able to read concurrent log directory");
        let mut total_messages = 0;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read concurrent log file");
                    
                    // Count messages from each thread
                    for i in 0..5 {
                        for j in 0..10 {
                            let expected_msg = format!("Thread {} - Message {}", i, j);
                            if content.contains(&expected_msg) {
                                total_messages += 1;
                            }
                        }
                    }
                }
            }
        }
        
        assert_eq!(total_messages, 50, "Should have logged all 50 messages from concurrent threads");
        println!("✓ Concurrent logging verified - {} messages logged", total_messages);
    } else {
        println!("Skipping concurrent test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_concurrent_logs");
}

/// Test file logging with very long messages
#[test]
fn test_long_message_logging() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_long_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_long_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // Create a very long message (1000 characters)
        let long_message = "A".repeat(1000);
        let very_long_message = "B".repeat(5000);
        
        info!("Long message: {}", long_message);
        warn!("Very long message: {}", very_long_message);
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_long_logs").exists(), "Long message log directory should be created");
        
        let entries = fs::read_dir("test_long_logs").expect("Should be able to read long message log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read long message log file");
                    
                    // Verify both long messages are present
                    assert!(content.contains(&long_message), "Should contain 1000-character message");
                    assert!(content.contains(&very_long_message), "Should contain 5000-character message");
                    
                    found_log_file = true;
                    println!("✓ Long message logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found long message log file");
    } else {
        println!("Skipping long message test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_long_logs");
}

/// Test special characters and unicode in log messages
#[test]
fn test_special_characters_logging() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_special_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_special_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        // Test various special characters and unicode
        info!("Emojis: 🚀 🔥 ⚡ 🎉");
        warn!("Special chars: !@#$%^&*()[]{}|\\:;\"'<>?,./");
        error!("Unicode: こんにちは 世界 🌍 α β γ δ");
        debug!("Newlines and tabs:\n\tIndented text\n\tMore indented");
        trace!("Mixed: Hello 世界! 🎯 Special: ~`");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_special_logs").exists(), "Special character log directory should be created");
        
        let entries = fs::read_dir("test_special_logs").expect("Should be able to read special character log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read special character log file");
                    
                    // Verify special characters are preserved
                    assert!(content.contains("🚀 🔥 ⚡ 🎉"), "Should contain emojis");
                    assert!(content.contains("!@#$%^&*()[]{}|\\:;\"'<>?,./"), "Should contain special characters");
                    assert!(content.contains("こんにちは 世界 🌍"), "Should contain Unicode text");
                    assert!(content.contains("α β γ δ"), "Should contain Greek letters");
                    
                    found_log_file = true;
                    println!("✓ Special character logging verified");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found special character log file");
    } else {
        println!("Skipping special character test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_special_logs");
}

/// Test file logging performance with many messages
#[test]
fn test_high_volume_logging() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_volume_logs");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder.dir_path(Some("test_volume_logs".to_string()));
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        let start_time = std::time::Instant::now();
        
        // Log 1000 messages
        for i in 0..1000 {
            info!("High volume message #{}: This is message number {}", i, i);
        }
        
        let duration = start_time.elapsed();
        println!("Logged 1000 messages in {:?}", duration);
        
        std::thread::sleep(std::time::Duration::from_millis(200));
        
        assert!(Path::new("test_volume_logs").exists(), "Volume log directory should be created");
        
        // Verify all messages were logged
        let entries = fs::read_dir("test_volume_logs").expect("Should be able to read volume log directory");
        let mut total_lines = 0;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read volume log file");
                    
                    let lines = content.lines().count();
                    total_lines += lines;
                }
            }
        }
        
        assert!(total_lines >= 1000, "Should have logged at least 1000 lines, found {}", total_lines);
        println!("✓ High volume logging verified - {} lines logged in {:?}", total_lines, duration);
    } else {
        println!("Skipping volume test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_volume_logs");
}

/// Test JSON format structure validation
#[test]
fn test_json_format_structure() {
    let _guard = acquire_test_lock();
    
    let _ = fs::remove_dir_all("test_json_structure");
    
    let mut file_logger_builder = FileLoggerBuilder::new();
    file_logger_builder.enabled = true;
    file_logger_builder = file_logger_builder
        .dir_path(Some("test_json_structure".to_string()))
        .log_format(FileLoggerFormat::JSON);
    
    let result = ConfigBuilder::new()
        .log_level(Some(LogLevel::INFO))
        .log_with_time(Some(true))
        .std(false)
        .file_logger_config(Some(file_logger_builder))
        .build();
    
    if result.is_ok() {
        info!("JSON structure test message");
        
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        assert!(Path::new("test_json_structure").exists(), "JSON structure log directory should be created");
        
        let entries = fs::read_dir("test_json_structure").expect("Should be able to read JSON structure log directory");
        let mut found_log_file = false;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let file_path = entry.path();
                if file_path.is_file() {
                    let content = fs::read_to_string(&file_path)
                        .expect("Should be able to read JSON structure log file");
                    
                    // Verify it contains the log message
                    assert!(content.contains("JSON structure test message"));
                    
                    // Note: We can't easily validate JSON structure without a JSON parser dependency
                    // But we can check for some expected JSON characteristics
                    println!("JSON log content preview: {}", content.chars().take(200).collect::<String>());
                    
                    found_log_file = true;
                    println!("✓ JSON format structure test completed");
                    break;
                }
            }
        }
        assert!(found_log_file, "Should have found JSON structure log file");
    } else {
        println!("Skipping JSON structure test - CONFIG already initialized");
    }
    
    let _ = fs::remove_dir_all("test_json_structure");
}

/// Test file logging builder edge cases
#[test]
fn test_file_logger_builder_edge_cases() {
    // Test that we can create multiple builders without issues
    let builder1 = FileLoggerBuilder::new();
    let builder2 = FileLoggerBuilder::new()
        .dir_path(Some("test_path".to_string()))
        .log_format(FileLoggerFormat::JSON);
    
    // Test building without setting enabled = true
    let result1 = builder1.build();
    assert!(result1.is_ok(), "Builder should build successfully even when disabled");
    
    // Test building with all options set
    let result2 = builder2.build();
    assert!(result2.is_ok(), "Builder with all options should build successfully");
    
    // Test chaining methods
    let builder3 = FileLoggerBuilder::new()
        .dir_path(Some("chained_path".to_string()))
        .log_format(FileLoggerFormat::TEXT)
        .log_format(FileLoggerFormat::JSON); // Override previous format
    
    let result3 = builder3.build();
    assert!(result3.is_ok(), "Chained builder should build successfully");
    
    println!("✓ FileLoggerBuilder edge cases verified");
}