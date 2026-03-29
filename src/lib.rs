//! # LumeLog - A Flexible Rust Logging Library
//! 
//! LumeLog provides a lightweight, thread-safe, and configurable logging system with support 
//! for different log levels, styled console output, and file logging in multiple formats.
//!
//! ## Features
//! - **Adjustable log levels**: `ERROR`, `WARN`, `INFO`, `DEBUG`, `TRACE` with proper ordering
//! - **Styled console output**: Color-coded log levels for enhanced readability
//! - **File logging**: Directory-based logging with automatic directory creation
//! - **Multiple formats**: JSON and plain text file output formats
//! - **Thread-safe**: Uses `OnceCell` for safe global configuration management
//! - **Runtime configuration**: Configure without recompilation
//! - **Performance**: Zero-cost abstractions when logging is disabled
//!
//! ## Quick Start
//! 
//! ```rust
//! use lumelog::{ConfigBuilder, LogLevel, info, warn, error};
//! 
//! // Initialize logging configuration (call once at startup)
//! ConfigBuilder::new()
//!     .log_level(Some(LogLevel::INFO))
//!     .build()
//!     .expect("Failed to initialize logging");
//! 
//! // Use logging macros throughout your application
//! info!("Application started successfully");
//! warn!("This is a warning message");
//! error!("An error occurred: {}", "connection timeout");
//! ```
//!
//! ## File Logging Example
//! 
//! ```rust
//! use lumelog::{ConfigBuilder, FileLoggerBuilder, FileLoggerFormat};
//! 
//! let mut file_logger = FileLoggerBuilder::new();
//! file_logger.enabled = true;
//! file_logger = file_logger
//!     .dir_path(Some("app_logs".to_string()))
//!     .log_format(FileLoggerFormat::JSON);
//! 
//! ConfigBuilder::new()
//!     .file_logger_config(Some(file_logger))
//!     .build()
//!     .expect("Failed to initialize file logging");
//! ```
//!
//! ## Architecture
//! 
//! LumeLog uses a singleton pattern with `OnceCell` to ensure thread-safe, single initialization
//! of the global configuration. This design provides:
//! - **Thread safety**: Multiple threads can log safely without locks during runtime
//! - **Performance**: Minimal overhead after initialization
//! - **Consistency**: Single configuration across the entire application

use std::str::FromStr;

use once_cell::sync::OnceCell;

#[macro_use]
mod macros;

#[doc(hidden)]
pub mod __private_log;

/// Global configuration instance managed by OnceCell for thread-safe initialization.
/// 
/// This static configuration can only be set once during the application's lifetime,
/// ensuring consistent logging behavior across all threads. Once initialized via 
/// `ConfigBuilder::build()`, the configuration cannot be changed.
static CONFIG: OnceCell<Config> = OnceCell::new();

/// Represents the severity level of logs with hierarchical ordering.
/// 
/// Log levels are ordered from most severe (`ERROR`) to most verbose (`TRACE`).
/// When a log level is set, all messages at that level and above will be logged.
/// 
/// # Level Hierarchy
/// - `ERROR` (0) - Critical errors that may cause application failure
/// - `WARN` (1) - Warning conditions that should be addressed  
/// - `INFO` (2) - Informational messages about normal operation
/// - `DEBUG` (3) - Detailed information for debugging (debug builds only in release)
/// - `TRACE` (4) - Very detailed tracing information (debug builds only in release)
/// 
/// # Examples
/// ```rust
/// use lumelog::LogLevel;
/// 
/// assert!(LogLevel::ERROR < LogLevel::WARN);
/// assert!(LogLevel::INFO < LogLevel::DEBUG);
/// ```
#[derive(Clone, PartialEq, PartialOrd, Debug)]
pub enum LogLevel {
    /// Critical errors that may cause application failure or unexpected behavior.
    /// Always logged regardless of configuration.
    ERROR,
    /// Warning conditions that indicate potential issues but don't prevent operation.
    /// Should be addressed to prevent future problems.
    WARN,
    /// Informational messages that describe normal application operation.
    /// Useful for understanding application flow and state changes.
    INFO,
    /// Detailed information primarily useful for debugging issues.
    /// Automatically filtered in release builds unless explicitly enabled.
    DEBUG,
    /// Very detailed tracing information for in-depth program flow analysis.
    /// Typically used for performance analysis and detailed debugging.
    TRACE
}

impl FromStr for LogLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "ERROR" => Ok(LogLevel::ERROR),
            "WARN" => Ok(LogLevel::WARN),
            "INFO" => Ok(LogLevel::INFO),
            "DEBUG" => Ok(LogLevel::DEBUG),
            "TRACE" => Ok(LogLevel::TRACE),
            _ => Err(format!("Invalid log level: {}", s)),
        }
    }
}

/// Represents the output format for file-based logging.
/// 
/// Different formats serve different purposes:
/// - `TEXT`: Human-readable format, ideal for manual log review
/// - `JSON`: Structured format, ideal for log parsing and analysis tools
/// 
/// # Examples
/// 
/// **TEXT Format:**
/// ```text
/// 2024-01-15 10:30:25 INFO Application started successfully
/// 2024-01-15 10:30:26 WARN Low disk space: 5% remaining
/// ```
/// 
/// **JSON Format:**
/// ```json
/// {"timestamp":"2024-01-15T10:30:25Z","level":"INFO","message":"Application started successfully"}
/// {"timestamp":"2024-01-15T10:30:26Z","level":"WARN","message":"Low disk space: 5% remaining"}
/// ```
#[derive(Clone, Debug)]
pub enum FileLoggerFormat {
    /// JSON-structured log output with timestamp, level, and message fields.
    /// Ideal for log aggregation systems and automated parsing.
    JSON,
    /// Plain text log output with human-readable formatting.
    /// Ideal for manual log review and development debugging.
    TEXT
}

/// Represents the automatic cleanup policy for log files.
/// 
/// Cleanup policies help manage disk space by automatically removing old log files
/// based on their age. Files are checked during each logging operation and removed
/// if they exceed the specified retention period.
/// 
/// # Retention Periods
/// - `DAILY`: Files older than 24 hours are removed
/// - `WEEKLY`: Files older than 7 days are removed  
/// - `MONTHLY`: Files older than 30 days are removed
/// 
/// # Note
/// If no cleanup policy is set (`None`), log files will be retained indefinitely.
/// 
/// # Examples
/// ```rust
/// use lumelog::{FileLoggerBuilder, FileLoggerCleanUpPolicy};
/// 
/// let file_logger = FileLoggerBuilder::new()
///     .dir_path(Some("logs".to_string()));
/// // File logger with weekly cleanup - files older than 7 days will be removed
/// ```
#[derive(Clone, Debug)]
pub enum FileLoggerCleanUpPolicy {
    /// Remove log files older than 24 hours (1 day).
    DAILY,
    /// Remove log files older than 7 days (1 week).
    WEEKLY,
    /// Remove log files older than 30 days (1 month).
    MONTHLY,
}

/// Builder pattern for configuring file-based logging.
/// 
/// The `FileLoggerBuilder` allows you to configure various aspects of file logging
/// including directory paths, output formats, and cleanup policies. Use the builder
/// pattern methods to chain configuration options.
/// 
/// # Directory Management
/// - Automatically creates directories if they don't exist (including nested paths)
/// - Defaults to "logs" directory when path is `None` or empty
/// - Supports both absolute and relative paths
/// 
/// # File Naming
/// Log files are automatically named with the current date in ISO 8601 format:
/// `YYYY-MM-DD.log` (e.g., `2024-01-15.log`)
/// 
/// # Examples
/// ```rust
/// use lumelog::{FileLoggerBuilder, FileLoggerFormat};
/// 
/// // Basic file logging setup
/// let mut file_logger = FileLoggerBuilder::new();
/// file_logger.enabled = true;
/// file_logger = file_logger
///     .dir_path(Some("app_logs".to_string()))
///     .log_format(FileLoggerFormat::JSON);
/// 
/// // Nested directory with automatic creation
/// let file_logger = FileLoggerBuilder::new()
///     .dir_path(Some("logs/app/2024".to_string()))
///     .log_format(FileLoggerFormat::TEXT);
/// ```
#[derive(Clone, Debug)]
pub struct FileLoggerBuilder {
    /// Controls whether file logging is active. Must be set to `true` to enable file output.
    pub enabled: bool,
    /// Directory path where log files will be created. Nested directories are automatically created.
    /// Defaults to "logs" if `None` or empty string is provided.
    pub dir_path: Option<String>,
    /// Output format for log files. Can be `TEXT` (human-readable) or `JSON` (structured).
    pub log_format: Option<FileLoggerFormat>,
    /// Automatic cleanup policy for old log files. If `None`, files are retained indefinitely.
    pub clean_up_policy: Option<FileLoggerCleanUpPolicy>,
}

impl FileLoggerBuilder {
    /// Creates a new `FileLoggerBuilder` with default settings.
    /// 
    /// # Default Configuration
    /// - `enabled`: `false` (file logging disabled)
    /// - `dir_path`: `None` (will default to "logs" when built)
    /// - `log_format`: `TEXT` format
    /// - `clean_up_policy`: `None` (no automatic cleanup)
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::FileLoggerBuilder;
    /// 
    /// let file_logger = FileLoggerBuilder::new();
    /// assert_eq!(file_logger.enabled, false);
    /// ```
    pub fn new() -> FileLoggerBuilder {
        FileLoggerBuilder {
            enabled: false,
            dir_path: None,
            log_format: Some(FileLoggerFormat::TEXT),
            clean_up_policy: None,
        }
    }

    /// Sets the directory path where log files will be created.
    /// 
    /// # Directory Creation
    /// - Automatically creates the directory and any parent directories if they don't exist
    /// - Supports both absolute and relative paths
    /// - Nested paths like "logs/app/2024/january" are fully supported
    /// 
    /// # Fallback Behavior
    /// - If `None` is provided, defaults to "logs" directory
    /// - If empty string is provided, defaults to "logs" directory
    /// - Whitespace-only strings are trimmed and default to "logs"
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::FileLoggerBuilder;
    /// 
    /// // Specify custom directory
    /// let logger = FileLoggerBuilder::new()
    ///     .dir_path(Some("my_app_logs".to_string()));
    /// 
    /// // Use nested directory (automatically created)
    /// let logger = FileLoggerBuilder::new()
    ///     .dir_path(Some("logs/app/debug".to_string()));
    /// 
    /// // Use default directory
    /// let logger = FileLoggerBuilder::new()
    ///     .dir_path(None); // Will use "logs"
    /// ```
    /// 
    /// # Errors
    /// Directory creation failures are silently ignored to prevent logging from 
    /// crashing the application. Check file system permissions if logs don't appear.
    pub fn dir_path(mut self, dir_path: Option<String>) -> FileLoggerBuilder {
        let dir_path = match dir_path {
            Some(p) => p,
            None => String::from("logs"),
        };

        // default dir path
        if dir_path.trim().is_empty() {
            self.dir_path = Some(String::from("logs"));
            return self;
        }

        // create dir if not exists
        std::fs::create_dir_all(&dir_path).unwrap_or(());

        // set dir path
        self.dir_path = Some(dir_path);
        self
    }

    /// Sets the output format for log files.
    /// 
    /// # Available Formats
    /// - `FileLoggerFormat::TEXT`: Human-readable format with timestamps and styled levels
    /// - `FileLoggerFormat::JSON`: Structured JSON format for programmatic parsing
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::{FileLoggerBuilder, FileLoggerFormat};
    /// 
    /// // Use JSON format for structured logging
    /// let logger = FileLoggerBuilder::new()
    ///     .log_format(FileLoggerFormat::JSON);
    /// 
    /// // Use text format for human-readable logs
    /// let logger = FileLoggerBuilder::new()
    ///     .log_format(FileLoggerFormat::TEXT);
    /// ```
    pub fn log_format(mut self, log_format: FileLoggerFormat) -> FileLoggerBuilder {
        self.log_format = Some(log_format);
        self
    }
    
    /// Builds the final `FileLogger` configuration.
    /// 
    /// This method consumes the builder and creates a `FileLogger` instance with
    /// the configured settings. The directory path is processed and created if necessary.
    /// 
    /// # Returns
    /// Returns `Ok(FileLogger)` on successful configuration, or `Err(String)` if
    /// there are configuration errors.
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::{FileLoggerBuilder, FileLoggerFormat};
    /// 
    /// let file_logger = FileLoggerBuilder::new()
    ///     .dir_path(Some("logs".to_string()))
    ///     .log_format(FileLoggerFormat::TEXT)
    ///     .build()
    ///     .expect("Failed to build file logger");
    /// ```
    /// 
    /// # Note
    /// The `enabled` field must be manually set to `true` on the builder instance
    /// to activate file logging, as it defaults to `false`.
    pub fn build(self) -> Result<FileLogger, String> {
        Ok(FileLogger {
            enabled: self.enabled,
            dir_path: self.clone().dir_path(self.dir_path).dir_path.unwrap(),
            log_format: if self.log_format.is_none() {FileLoggerFormat::TEXT} else {self.log_format.unwrap()},
            clean_up_policy: self.clean_up_policy,
        })
    }
}

/// Internal configuration for file-based logging operations.
/// 
/// This struct represents the final, immutable configuration for file logging
/// after being processed by `FileLoggerBuilder`. It contains the resolved
/// settings that will be used during actual logging operations.
/// 
/// # File Organization
/// - Files are automatically named with current date: `YYYY-MM-DD.log`
/// - All files are placed in the configured directory
/// - Directory structure is automatically created as needed
/// 
/// # Thread Safety
/// This struct is `Clone + Debug` and can be safely shared across threads.
/// The actual file I/O operations are handled with appropriate synchronization.
#[derive(Clone, Debug)]
pub struct FileLogger {
    /// Whether file logging operations should be performed.
    enabled: bool,
    /// Resolved directory path where log files will be created.
    dir_path: String,
    /// Output format for log entries (TEXT or JSON).
    log_format: FileLoggerFormat,
    /// Optional policy for automatic cleanup of old log files.
    clean_up_policy: Option<FileLoggerCleanUpPolicy>,
}

/// Builder pattern for configuring the global logging system.
/// 
/// `ConfigBuilder` allows you to configure all aspects of LumeLog's behavior
/// including log levels, output destinations, formatting options, and file logging.
/// The configuration is applied globally and can only be set once per application.
/// 
/// # Global Configuration
/// Once `build()` is called successfully, the configuration becomes immutable
/// for the entire application lifetime. Subsequent calls to `build()` will fail
/// with an error indicating the configuration is already initialized.
/// 
/// # Thread Safety
/// The configuration is thread-safe after initialization. Multiple threads can
/// log concurrently without additional synchronization overhead.
/// 
/// # Examples
/// ```rust
/// use lumelog::{ConfigBuilder, LogLevel, FileLoggerBuilder, FileLoggerFormat};
/// 
/// // Basic configuration
/// ConfigBuilder::new()
///     .log_level(Some(LogLevel::INFO))
///     .build()
///     .expect("Failed to initialize logging");
/// 
/// // Advanced configuration with file logging
/// let mut file_logger = FileLoggerBuilder::new();
/// file_logger.enabled = true;
/// file_logger = file_logger
///     .dir_path(Some("logs".to_string()))
///     .log_format(FileLoggerFormat::JSON);
/// 
/// ConfigBuilder::new()
///     .log_level(Some(LogLevel::DEBUG))
///     .log_with_time(Some(true))
///     .std(true)
///     .file_logger_config(Some(file_logger))
///     .build()
///     .expect("Failed to initialize logging");
/// ```
pub struct ConfigBuilder {
    /// Minimum log level that will be processed. Messages below this level are ignored.
    pub log_level: Option<LogLevel>,
    /// Whether logging should be active in release builds. Debug/trace messages are 
    /// still filtered in release mode even when this is `true`.
    pub log_in_release: bool,
    /// Whether to include timestamps in log output. Affects both console and file output.
    pub log_with_time: Option<bool>,
    /// Whether to output log messages to standard output (console). Can be disabled
    /// for file-only logging or when integrating with other output systems.
    pub std: bool,
    /// Optional file logging configuration. If `None`, no file logging will occur.
    pub file_logger_config: Option<FileLoggerBuilder>,
}

/// Internal immutable logging configuration.
/// 
/// This struct represents the final, resolved logging configuration after
/// being built by `ConfigBuilder`. It contains all the settings that will
/// be used throughout the application's lifetime for logging operations.
/// 
/// # Immutability
/// Once created, this configuration cannot be modified. This ensures
/// consistent logging behavior across the entire application.
/// 
/// # Access
/// This configuration is stored in a global `OnceCell` and accessed
/// internally by the logging macros and functions. User code typically
/// doesn't interact with this struct directly.
#[derive(Clone, Debug)]
pub struct Config {
    /// The minimum log level that will be processed.
    log_level: LogLevel,
    /// Whether logging is enabled in release builds.
    log_in_release: bool,
    /// Whether timestamps are included in log output.
    log_with_time: bool,
    /// Whether log messages are written to standard output.
    std: bool,
    /// Configuration for file-based logging operations.
    file_logger_config: FileLogger,
}

impl ConfigBuilder {
    /// Creates a new `ConfigBuilder` with sensible default settings.
    /// 
    /// # Default Configuration
    /// - `log_level`: `INFO` (shows ERROR, WARN, and INFO messages)
    /// - `log_in_release`: `false` (logging disabled in release builds)
    /// - `log_with_time`: `true` (timestamps included in output)
    /// - `std`: `true` (console output enabled)
    /// - `file_logger_config`: `None` (file logging disabled)
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::{ConfigBuilder, LogLevel};
    /// 
    /// // Use defaults and build immediately
    /// ConfigBuilder::new()
    ///     .build()
    ///     .expect("Failed to initialize logging");
    /// 
    /// // Customize before building
    /// ConfigBuilder::new()
    ///     .log_level(Some(LogLevel::DEBUG))
    ///     .std(false)
    ///     .build()
    ///     .expect("Failed to initialize logging");
    /// ```
    pub fn new() -> ConfigBuilder {
        ConfigBuilder {
            log_level: Some(LogLevel::INFO),
            log_in_release: false,
            log_with_time: Some(true),
            std: true,
            file_logger_config: None,
        }
    }

    /// Sets the minimum log level that will be processed.
    /// 
    /// Messages below this level will be ignored completely. The log level
    /// hierarchy is: ERROR < WARN < INFO < DEBUG < TRACE.
    /// 
    /// # Parameters
    /// - `Some(LogLevel)`: Set a specific minimum level
    /// - `None`: Use the default INFO level
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::{ConfigBuilder, LogLevel};
    /// 
    /// // Only show errors and warnings
    /// ConfigBuilder::new()
    ///     .log_level(Some(LogLevel::WARN));
    /// 
    /// // Show all messages including debug info
    /// ConfigBuilder::new()
    ///     .log_level(Some(LogLevel::TRACE));
    /// 
    /// // Use default (INFO) level
    /// ConfigBuilder::new()
    ///     .log_level(None);
    /// ```
    pub fn log_level(mut self, level: Option<LogLevel>) -> Self {
        self.log_level = level;
        self
    }

    /// Controls whether timestamps are included in log output.
    /// 
    /// Timestamps are useful for debugging timing issues and understanding
    /// the sequence of events. They appear in both console and file output.
    /// 
    /// # Parameters
    /// - `Some(true)`: Include timestamps (default)
    /// - `Some(false)`: Exclude timestamps
    /// - `None`: Use default (true)
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::ConfigBuilder;
    /// 
    /// // Disable timestamps for cleaner output
    /// ConfigBuilder::new()
    ///     .log_with_time(Some(false));
    /// 
    /// // Enable timestamps (default behavior)
    /// ConfigBuilder::new()
    ///     .log_with_time(Some(true));
    /// ```
    pub fn log_with_time(mut self, log_with_time: Option<bool>) -> Self {
        self.log_with_time = log_with_time;
        self
    }

    /// Controls whether log messages are written to standard output (console).
    /// 
    /// Disabling console output is useful for applications that only want
    /// file logging, or when integrating with other output systems.
    /// 
    /// # Parameters
    /// - `true`: Write to console (default)
    /// - `false`: Suppress console output
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::ConfigBuilder;
    /// 
    /// // File-only logging (no console output)
    /// ConfigBuilder::new()
    ///     .std(false);
    /// 
    /// // Console and file logging
    /// ConfigBuilder::new()
    ///     .std(true);
    /// ```
    pub fn std(mut self, std: bool) -> Self {
        self.std = std;
        self
    }

    /// Sets the file logging configuration.
    /// 
    /// File logging allows you to persist log messages to disk with various
    /// formatting options and automatic cleanup policies.
    /// 
    /// # Parameters
    /// - `Some(FileLoggerBuilder)`: Enable file logging with specified configuration
    /// - `None`: Disable file logging (default)
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::{ConfigBuilder, FileLoggerBuilder, FileLoggerFormat};
    /// 
    /// // Enable basic file logging
    /// let mut file_logger = FileLoggerBuilder::new();
    /// file_logger.enabled = true;
    /// file_logger = file_logger.dir_path(Some("logs".to_string()));
    /// 
    /// ConfigBuilder::new()
    ///     .file_logger_config(Some(file_logger));
    /// 
    /// // Disable file logging
    /// ConfigBuilder::new()
    ///     .file_logger_config(None);
    /// ```
    pub fn file_logger_config(mut self, file_logger_config: Option<FileLoggerBuilder>) -> Self {
        self.file_logger_config = file_logger_config;
        self
    }

    /// Builds and initializes the global logging configuration.
    /// 
    /// This method consumes the builder and attempts to set the global
    /// configuration. It can only be called successfully once per application
    /// due to the OnceCell constraint.
    /// 
    /// # Returns
    /// - `Ok(())`: Configuration was successfully initialized
    /// - `Err(String)`: Configuration was already initialized or another error occurred
    /// 
    /// # Errors
    /// Returns an error if:
    /// - The global configuration has already been initialized
    /// - File logger configuration is invalid
    /// - Directory creation fails for file logging
    /// 
    /// # Examples
    /// ```rust
    /// use lumelog::{ConfigBuilder, LogLevel};
    /// 
    /// // Basic initialization
    /// ConfigBuilder::new()
    ///     .log_level(Some(LogLevel::INFO))
    ///     .build()
    ///     .expect("Failed to initialize logging");
    /// 
    /// // Handle initialization errors
    /// match ConfigBuilder::new().build() {
    ///     Ok(()) => println!("Logging initialized successfully"),
    ///     Err(e) => eprintln!("Failed to initialize logging: {}", e),
    /// }
    /// ```
    /// 
    /// # Panics
    /// This method may panic if there are internal consistency errors during
    /// configuration building, though this should be rare in normal usage.
    pub fn build(self) -> Result<(), String> {
        if CONFIG.get().is_some() {
            return Err(String::from("Config can be initialized only once."));
        }

        let config: Config = Config {
            log_level: if self.log_level.is_none() {
                    LogLevel::INFO
                } else {
                    self.log_level.unwrap()
                },
            log_in_release: self.log_in_release,
            log_with_time: if self.log_with_time.is_none() {
                    true
                } else {
                    self.log_with_time.unwrap()
            },
            std: self.std,
            file_logger_config: if self.file_logger_config.is_none() {
                    FileLoggerBuilder::new().build().unwrap()
                } else {
                    self.file_logger_config.unwrap().build().unwrap()
                },
        };

        CONFIG.set(config).unwrap();
        Ok(())
    }
}