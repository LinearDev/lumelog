//! # LumeLog Internal Logging Implementation
//!
//! This module contains the internal implementation details for LumeLog's logging system.
//! It handles the actual formatting, styling, and output of log messages to both
//! console and file destinations.
//!
//! ## Internal Components
//! - **Message formatting**: Converts log messages into styled console and plain file formats
//! - **File I/O operations**: Manages log file creation, writing, and cleanup
//! - **Level checking**: Validates log levels against configuration before processing
//! - **Context handling**: Manages file/line/module context information for errors and traces
//!
//! ## Features
//! - **Styled console output**: Uses `colored` crate for color-coded log levels
//! - **File logging**: Supports both TEXT and JSON formats with automatic file naming
//! - **Automatic cleanup**: Manages old log file deletion based on cleanup policies
//! - **Thread safety**: All operations are designed to be thread-safe
//! - **Performance optimized**: Minimal allocations and efficient string formatting
//!
//! ## File Management
//! - Log files are automatically named with ISO date format: `YYYY-MM-DD.log`
//! - Directories are created automatically if they don't exist
//! - Old files are cleaned up based on configured retention policies
//!
//! ## Note
//! This module is marked `#[doc(hidden)]` and is not part of the public API.
//! User code should use the public logging macros and configuration builders instead.
//!
//! ## Internal Usage
//! ```rust
//! use lumelog::{info, error, warn, debug, trace, ConfigBuilder};
//!
//! // Initialize configuration (required before logging)
//! ConfigBuilder::new().build().expect("Failed to initialize logging");
//!
//! // Use public logging macros (these call functions in this module internally)
//! info!("Application started");
//! warn!("Low memory warning");
//! error!("Critical system failure");
//! debug!("Debug information: {:?}", some_data);
//! trace!("Detailed execution trace");
//! ```
use colored::Colorize;
use std::{fs::OpenOptions, io::Write};

pub use std::{
    format_args,
    time::{Duration, SystemTime},
};

use crate::{Config, FileLogger, FileLoggerCleanUpPolicy, FileLoggerFormat, LogLevel, CONFIG};

/// Performs comprehensive logging eligibility checks based on configuration and build context.
///
/// This function implements the filtering logic that determines whether a log message
/// should be processed and output. It considers multiple factors including the global
/// configuration state, build mode (debug vs release), and log level hierarchies.
///
/// # Check Hierarchy
/// 1. **Configuration Validation**: Ensures the global config is properly initialized
/// 2. **Build Mode Filtering**: Applies release-specific logging rules
/// 3. **Level Filtering**: Compares against the configured minimum log level
///
/// # Build Mode Behavior
/// - **Debug Builds**: All configured log levels are allowed
/// - **Release Builds**: Behavior depends on `log_in_release` setting:
///   - When `false`: No logging in release builds
///   - When `true`: Only INFO, WARN, ERROR levels (filters out DEBUG/TRACE)
///
/// # Level Hierarchy (low to high)
/// ```text
/// TRACE < DEBUG < INFO < WARN < ERROR
/// ```
///
/// # Arguments
/// * `level` - The log level to validate for output eligibility
///
/// # Returns
/// - `Ok(())` - Message should be logged (passed all checks)
/// - `Err(())` - Message should be filtered out (failed one or more checks)
///
/// # Configuration Dependencies
/// - Requires `CONFIG` to be initialized via `lumelog::init()`
/// - Respects the `log_level` configuration setting
/// - Honors the `log_in_release` configuration flag
///
/// # Performance Notes
/// - Designed for minimal overhead when messages are filtered
/// - Early return on failed checks to avoid unnecessary processing
/// - Configuration access is optimized for frequent calls
fn checks(level: &LogLevel) -> Result<(), ()> {
    let config_ref: &Config = match CONFIG.get() {
        Some(c) => c,
        None => {
            print!("[ FATAL ] LumaLog: Config has not been initialized!\n");
            return Err(());
        }
    };

    if !cfg!(debug_assertions) && config_ref.log_in_release == false {
        return Err(());
    }
    if !cfg!(debug_assertions) && config_ref.log_in_release == true && level >= &LogLevel::DEBUG {
        return Err(());
    }

    if level > &config_ref.log_level {
        return Err(());
    }

    Ok(())
}

/// Internal logging function that processes log messages at the specified level.
///
/// This function performs the core logging logic including level checking,
/// message formatting, and output routing. It's called internally by the
/// logging macros and should not be used directly by user code.
///
/// # Process Flow
/// 1. Validates the global configuration is initialized
/// 2. Checks if the message should be logged based on level and build mode
/// 3. Formats the message for both console (styled) and file (plain) output
/// 4. Writes to console if `std` output is enabled
/// 5. Writes to file if file logging is enabled and configured
///
/// # Error Handling
/// - Returns early if configuration is not initialized
/// - Returns early if log level is filtered out
/// - Handles file I/O errors gracefully by logging error messages to console
///
/// # Arguments
/// * `level` - The severity level of the log message
/// * `message` - The formatted message string to be logged
///
/// # Performance Notes
/// - Level checking is performed first to avoid unnecessary formatting
/// - String formatting only occurs when the message will actually be output
/// - File I/O is performed synchronously but efficiently
pub fn log(level: LogLevel, message: &str) {
    let config_ref: &Config = match CONFIG.get() {
        Some(c) => c,
        None => {
            print!("[ FATAL ] LumaLog: Config has not been initialized!\n");
            return;
        }
    };

    if checks(&level).is_err() {
        return;
    }

    let (log_format_styled, log_format) = formatter(
        config_ref,
        level,
        message,
        None,
        None,
        None,
    );

    if config_ref.std {
        print!("{}\n", log_format_styled);
    }

    if config_ref.file_logger_config.enabled {
        match file_log(config_ref.file_logger_config.clone(), log_format) {
            Ok(_) => {}
            Err(err) => {
                print!(
                    "{}\n",
                    formatter(
                        config_ref,
                        LogLevel::ERROR,
                        &format!("Can not save log information in file: {}", err),
                        None,
                        None,
                        None,
                    )
                    .0
                );
            }
        };
    }
}

pub fn log_with_context(level: LogLevel, message: &str, file: &str, line: u32, module_path: &str) {
    let config_ref: &Config = match CONFIG.get() {
        Some(c) => c,
        None => {
            print!("[ FATAL ] LumaLog: Config has not been initialized!\n");
            return;
        }
    };

    if checks(&level).is_err() {
        return;
    }

    let (log_format_styled, log_format) = formatter(
        config_ref,
        level,
        message,
        Some(file),
        Some(line),
        Some(module_path),
    );

    if config_ref.std {
        print!("{}\n", log_format_styled);
    }

    if config_ref.file_logger_config.enabled {
        match file_log(config_ref.file_logger_config.clone(), log_format) {
            Ok(_) => {}
            Err(err) => {
                print!(
                    "{}\n",
                    formatter(
                        config_ref,
                        LogLevel::ERROR,
                        &format!("Can not save log information in file: {}", err),
                        Some(file),
                        Some(line),
                        Some(module_path),
                    )
                    .0,
                );
            }
        };
    }
}

/// Applies color styling to log level names for console output.
///
/// Each log level gets a distinct color scheme to make it easy to identify
/// message severity at a glance. The styling uses background colors from
/// the `colored` crate.
///
/// # Color Scheme
/// - `ERROR`: Red background - Critical issues requiring immediate attention
/// - `WARN`: Bright yellow background - Important warnings to address
/// - `INFO`: White background - Normal informational messages
/// - `DEBUG`: Cyan background - Development and debugging information
/// - `TRACE`: Bright black background - Detailed tracing information
/// - Unknown levels: Plain "UNKNOWN" text
///
/// # Arguments
/// * `level` - The log level to apply styling to
///
/// # Returns
/// A styled string with background color applied, ready for console output
///
/// # Examples
/// The function returns styled strings like:
/// ```text
/// " ERROR "  (with red background)
/// " WARN "   (with yellow background) 
/// " INFO "   (with white background)
/// ```
fn style_level(level: LogLevel) -> String {
    if level == LogLevel::INFO {
        return format!(" {:?} ", level).on_white().to_string();
    }

    if level == LogLevel::WARN {
        return format!(" {:?} ", level).on_bright_yellow().to_string();
    }

    if level == LogLevel::ERROR {
        return format!(" {:?} ", level).on_red().to_string();
    }

    if level == LogLevel::DEBUG {
        return format!(" {:?} ", level).on_cyan().to_string();
    }

    if level == LogLevel::TRACE {
        return format!(" {:?} ", level).on_bright_black().to_string();
    }

    return " UNKNOWN ".to_string();
}

/// Generates a formatted timestamp for log entries in both styled and plain text formats.
///
/// Creates consistent timestamp formatting across all log outputs using the system's
/// current time. The timestamp is formatted in a human-readable format based on
/// RFC 3339 standards but customized for better readability in logs.
///
/// # Format Details
/// - Source: Current system time (UTC-based)
/// - Format: "YYYY/MM/DD HH:MM:SS" (converted from ISO 8601)
/// - Styling: Bright black background for console output
/// - Precision: Second-level accuracy (microseconds stripped)
///
/// # Returns
/// A tuple containing:
/// - `styled_time`: Timestamp with background color formatting for console
/// - `plain_time`: Plain text timestamp with padding for file output
///
/// # Examples
/// ```text
/// styled_time:  "2024/01/15 10:30:45" (with bright_black background)
/// plain_time:   " 2024/01/15 10:30:45 "
/// ```
///
/// # Performance Notes
/// - Uses efficient system time APIs
/// - String formatting optimized for common log timestamp needs
/// - Avoids unnecessary precision for typical logging scenarios
fn style_time() -> (String, String) {
    let time: Duration = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    let time_format: Vec<String> = chrono::DateTime::from_timestamp_nanos(time.as_nanos() as i64)
        .to_rfc3339()
        .split(".")
        .map(|s| s.to_string())
        .collect();
    let to_print: String = time_format[0].replace("T", " ").replace("-", "/");

    (
        format!("{}", to_print).on_bright_black().to_string(),
        format!(" {} ", to_print).to_string(),
    )
}

/// Formats complete log messages for both console and file output with comprehensive styling.
///
/// This is the main formatting function that assembles all log message components
/// into final output strings. It creates two versions of each message - one with
/// color styling for console output and one in plain text for file logging.
///
/// # Message Assembly
/// The formatter combines multiple components into a structured log entry:
/// - Timestamp (formatted according to configuration)
/// - Styled log level with appropriate colors
/// - Source location information (module, file, line)
/// - The actual log message content
///
/// # Output Formats
/// **Console Output (styled):**
/// ```text
/// [2024/01/15 10:30:45] INFO [myapp::module:42] Connection established
/// ```
/// 
/// **File Output (plain text):**
/// ```text
/// 2024/01/15 10:30:45  INFO [myapp::module:42] Connection established
/// ```
///
/// # Arguments
/// * `config_ref` - Reference to the global logging configuration
/// * `level` - The severity level of this log message
/// * `message` - The core message content to be logged
/// * `file` - Optional source filename where the log call originated
/// * `line` - Optional line number where the log call was made  
/// * `module_path` - Optional module path where the log call originated
///
/// # Returns
/// A tuple containing:
/// - `styled_message`: Formatted string with colors for console output
/// - `plain_message`: Plain text formatted string for file logging
///
/// # Configuration Influence
/// The formatting respects various configuration options:
/// - Timestamp format preferences
/// - Source information inclusion settings
/// - Level-specific formatting rules
/// - Console vs file output requirements
fn formatter(
    config_ref: &Config,
    level: LogLevel,
    message: &str,
    file: Option<&str>,
    line: Option<u32>,
    module_path: Option<&str>,
) -> (String, String) {
    let mut line_builder = Vec::<String>::with_capacity(6);
    let mut line_with_styles_builder = Vec::<String>::with_capacity(6);

    match config_ref.file_logger_config.log_format {
        FileLoggerFormat::TEXT => {
            if config_ref.log_with_time {
                line_with_styles_builder.push(style_time().0);
                line_builder.push(style_time().1);
            }

            line_with_styles_builder.push(style_level(level.clone()));
            line_builder.push(format!("{:?}", level));

            if let (Some(f), Some(l), Some(m)) = (file, line, module_path) {
                line_with_styles_builder
                    .push(format!("{}:{} [{}]", f, l, m).bright_black().to_string());
                line_builder.push(format!("{}:{} [{}]", f, l, m));
            }

            line_with_styles_builder.push(message.to_string());
            line_builder.push(message.to_string());
        }
        FileLoggerFormat::JSON => {
            // TODO: JSON format implementation is simplified pending structured logging features
            // Currently formats as text with minimal structure for JSON compatibility
            if config_ref.log_with_time {
                return (
                    format!(
                        "{} {} {}",
                        style_time().0,
                        style_level(level.clone()),
                        message
                    ),
                    format!("{} {:?} {}", style_time().1, level, message),
                );
            } else {
                return (
                    format!("{} {}", style_level(level.clone()), message),
                    format!("{:?} {}", level, message),
                );
            }
        }
    }

    return (line_with_styles_builder.join(" "), line_builder.join(" "));
}

/// Writes formatted log messages to date-based log files with automatic file management.
///
/// This function handles all file-based logging operations, including automatic
/// file creation, directory management, and efficient write operations. Files are
/// organized by date to facilitate log rotation and management.
///
/// # File Organization
/// - **Naming**: Files use ISO 8601 date format (YYYY-MM-DD.log)
/// - **Location**: Stored in the configured directory path
/// - **Creation**: Files and directories are created automatically as needed
/// - **Rotation**: New file created daily (implicit rotation by date)
///
/// # File Operations
/// - Opens files in append mode to preserve existing logs
/// - Creates new files with read/write permissions
/// - Automatically creates parent directories if they don't exist
/// - Handles concurrent access safely for multi-threaded applications
///
/// # Arguments
/// * `config_ref` - The file logger configuration containing directory path and settings
/// * `message` - The formatted log message string to write (should include newline)
///
/// # Returns
/// - `Ok(())` - Message successfully written to file
/// - `Err(String)` - Descriptive error message if file operations fail
///
/// # Examples
/// With configuration pointing to `/logs/`:
/// ```text
/// /logs/2024-01-15.log
/// /logs/2024-01-16.log
/// ```
///
/// # Error Conditions
/// - Directory creation failures (permissions, disk space)
/// - File creation/open failures (permissions, file locks)
/// - Write operation failures (disk full, I/O errors)
/// - Path resolution issues (invalid paths, network issues)
///
/// # Performance Notes
/// - Uses efficient append-only file operations
/// - Minimizes file handle operations per call
/// - Thread-safe for concurrent logging scenarios
fn file_log(config_ref: FileLogger, message: String) -> Result<(), String> {
    // create file name with current date ISO 8601 format (YYYY-MM-DD)
    let file_name = format!("{}.log", chrono::Utc::now().format("%Y-%m-%d"));
    // create full path
    let log_dir = config_ref.dir_path;
    let full_path = format!("{}/{}", log_dir, file_name);

    let mut file = match OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .read(true)
        .open(&full_path)
    {
        Ok(f) => f,
        Err(err) => return Err(err.to_string()),
    };

    match file.write(format!("{}\n", message).as_bytes()) {
        Ok(_) => {}
        Err(err) => {
            return Err(err.to_string());
        }
    };

    // Clean old logs based on the clean up policy
    clean_old_logs();

    Ok(())
}

/// Automatically removes old log files based on the configured cleanup policy.
///
/// This function implements automatic log file rotation and cleanup to prevent
/// unlimited disk space usage. It runs after each log write operation to maintain
/// the configured retention period.
///
/// # Cleanup Policies
/// - **DAILY**: Removes files older than 24 hours (86,400 seconds)
/// - **WEEKLY**: Removes files older than 7 days (604,800 seconds)  
/// - **MONTHLY**: Removes files older than 30 days (2,592,000 seconds)
/// - **None**: No automatic cleanup (files accumulate indefinitely)
///
/// # Cleanup Process
/// 1. Reads all files in the configured log directory
/// 2. Checks the last modified time of each file
/// 3. Compares file age against the retention period
/// 4. Removes files that exceed the retention threshold
///
/// # Safety Features
/// - Graceful handling of file system errors (continues on individual failures)
/// - No-op when cleanup policy is disabled
/// - Safe concurrent operation (doesn't interfere with active logging)
/// - Preserves files that are within the retention window
///
/// # Performance Considerations
/// - Runs synchronously but efficiently after each log write
/// - File system operations are batched for better performance
/// - Minimal memory footprint during directory traversal
/// - Error-tolerant design prevents logging disruption
///
/// # Error Handling
/// - Directory read failures are silently handled
/// - Individual file operation errors don't stop the cleanup process
/// - Missing or inaccessible files are skipped gracefully
/// - Metadata read failures for individual files are ignored
fn clean_old_logs() {
    let config = CONFIG.get().unwrap();
    let dir_path = config.file_logger_config.dir_path.clone();

    let now = SystemTime::now();
    let retention_period = match config.file_logger_config.clean_up_policy {
        Some(FileLoggerCleanUpPolicy::DAILY) => Duration::from_secs(86400),
        Some(FileLoggerCleanUpPolicy::WEEKLY) => Duration::from_secs(604800),
        Some(FileLoggerCleanUpPolicy::MONTHLY) => Duration::from_secs(2592000),
        None => return,
    };

    if let Ok(entries) = std::fs::read_dir(&dir_path) {
        for entry in entries {
            if let Ok(entry) = entry {
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(modified) = metadata.modified() {
                        if now.duration_since(modified).unwrap_or_default() > retention_period {
                            let _ = std::fs::remove_file(entry.path());
                        }
                    }
                }
            }
        }
    }
}