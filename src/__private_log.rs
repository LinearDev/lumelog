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
//! let some_data = vec![1, 2, 3];
//! debug!("Debug information: {:?}", some_data);
//! trace!("Detailed execution trace");
//! ```
use crate::formatter::formatter;
use crate::sink::file_log;

pub use std::{
    format_args,
    time::{Duration, SystemTime},
};

use crate::{Config, LogLevel, CONFIG};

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
fn should_log(config_ref: &Config, level: &LogLevel) -> bool {
    // Release builds either stay silent or drop the two chattiest levels,
    // depending on `log_in_release`.
    if !cfg!(debug_assertions) {
        if !config_ref.log_in_release {
            return false;
        }

        if level >= &LogLevel::DEBUG {
            return false;
        }
    }

    level <= &config_ref.log_level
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
/// Cheap pre-check used by the macros before they format their arguments.
///
/// Without it every call site pays for building a string that `log` may then
/// drop: `debug!("payload = {:?}", big)` formatted `big` in full even in a
/// release build where DEBUG is switched off.
///
/// Returns `true` when the configuration is missing, so `log` still gets to
/// print its FATAL notice instead of the macro swallowing it.
pub fn enabled(level: &LogLevel) -> bool {
    match CONFIG.get() {
        Some(config_ref) => should_log(config_ref, level),
        None => true,
    }
}

pub fn log(level: LogLevel, message: &str) {
    emit(level, message, None, None, None, Vec::new());
}

/// Same as [`log`], with the call site attached.
pub fn log_with_context(level: LogLevel, message: &str, file: &str, line: u32, module_path: &str) {
    emit(level, message, Some(file), Some(line), Some(module_path), Vec::new());
}

/// Same again, with key/value pairs attached to this one record.
///
/// The macros build the vector only after the level check, so a dropped record
/// pays for neither the message nor the fields.
pub fn log_with_fields(
    level: LogLevel,
    message: &str,
    file: Option<&str>,
    line: Option<u32>,
    module_path: Option<&str>,
    fields: Vec<(String, String)>,
) {
    emit(level, message, file, line, module_path, fields);
}

/// The single path every macro ends up on.
///
/// `log` and `log_with_context` used to be two copies of these forty lines that
/// differed only in whether the call site was passed along.
fn emit(
    level: LogLevel,
    message: &str,
    file: Option<&str>,
    line: Option<u32>,
    module_path: Option<&str>,
    fields: Vec<(String, String)>,
) {
    let config_ref: &Config = match CONFIG.get() {
        Some(c) => c,
        None => {
            println!("[ FATAL ] LumeLog: Config has not been initialized!");
            return;
        }
    };

    if !should_log(config_ref, &level) {
        return;
    }

    let (styled, plain) = formatter(config_ref, level, message, file, line, module_path, fields);

    if config_ref.std {
        println!("{}", styled);
    }

    if config_ref.file_logger_config.enabled {
        if let Err(err) = file_log(&config_ref.file_logger_config, &plain) {
            // Printed regardless of `std`: losing logs silently is worse than
            // an unexpected line on stdout.
            println!(
                "{}",
                formatter(
                    config_ref,
                    LogLevel::ERROR,
                    &format!("Can not save log information in file: {}", err),
                    file,
                    line,
                    module_path,
                    Vec::new(),
                )
                .0
            );
        }
    }
}
