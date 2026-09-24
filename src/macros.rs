//! # Logging Macros for LumeLog
//!
//! This module provides convenient macros for logging at different severity levels.
//! These macros are the primary interface for logging in LumeLog and provide
//! zero-cost abstractions when logging is disabled.
//!
//! ## Available Macros
//! - `info!` - Informational messages about normal operation
//! - `warn!` - Warning conditions that should be addressed  
//! - `error!` - Critical errors with optional context information
//! - `debug!` - Detailed debugging information (filtered in release builds)
//! - `trace!` - Very detailed tracing with context information
//!
//! ## Features
//! - **Zero-cost abstractions**: When logging is disabled, macros compile to nothing
//! - **Automatic formatting**: Support for `format!`-style string interpolation
//! - **Context information**: `error!` and `trace!` automatically include file, line, and module info
//! - **Level filtering**: Messages are automatically filtered based on configured log level
//! - **Thread-safe**: All macros are safe to use from multiple threads concurrently
//!
//! ## Usage Examples
//!
//! ```rust
//! use lumelog::{info, error, warn, debug, trace, ConfigBuilder};
//!
//! // Initialize logging first
//! ConfigBuilder::new().build().expect("Failed to initialize logging");
//!
//! // Basic logging
//! info!("Application started successfully");
//! warn!("Configuration file not found, using defaults");
//! error!("Database connection failed");
//!
//! // Formatted logging with variables
//! let user_id = 42;
//! let username = "alice";
//! info!("User {} (ID: {}) logged in", username, user_id);
//! warn!("User {} has {} failed login attempts", username, 3);
//! error!("Failed to process request for user {}: {}", username, "timeout");
//!
//! // Debug and trace (include context information)
//! debug!("Processing batch of {} items", 100);
//! trace!("Entering critical section");
//! ```
//!
//! ## Performance Notes
//! - Macros are designed for minimal runtime overhead
//! - String formatting only occurs when the message will actually be logged
//! - Context information (file, line, module) is captured at compile time

/// Logs an informational message at `INFO` level.
///
/// Info messages describe normal application operation and are useful for 
/// understanding application flow. They are logged when the configured log
/// level is `INFO` or more verbose (`DEBUG`, `TRACE`).
///
/// # Formatting
/// This macro supports the same formatting syntax as `format!` and `println!`:
/// - `info!("message")` - Simple string message
/// - `info!("template {}", value)` - Format string with arguments
/// - `info!("multiple {} values {}", val1, val2)` - Multiple arguments
///
/// # Performance
/// String formatting only occurs if the message will actually be logged,
/// making this macro very efficient when logging is disabled.
///
/// # Examples
/// ```rust
/// use lumelog::info;
///
/// // Simple message
/// info!("Application startup completed");
///
/// // Formatted messages
/// let port = 8080;
/// info!("Server listening on port {}", port);
///
/// let user = "alice";
/// let session_id = "abc123";
/// info!("User {} logged in with session {}", user, session_id);
/// ```
#[macro_export]
macro_rules! info {
    // Message plus fields: info!("order created"; order_id = 42)
    ($message:expr; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::INFO) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::INFO,
                $message,
                None, None, None,
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message plus fields
    ($message:expr, $($arg:expr),+ ; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::INFO) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::INFO,
                ::std::format!($message, $($arg),+).as_str(),
                None, None, None,
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message case
    ($message:expr, $($arg:tt)+) => {
        // The level is checked before the arguments are formatted: a dropped
        // record must not cost a string.
        if $crate::__private_log::enabled(&$crate::LogLevel::INFO) {
            $crate::__private_log::log(
                $crate::LogLevel::INFO,
                ::std::format!($message, $($arg)+).as_str(),
            );
        }
    };
    // Simple message case — nothing to format, so nothing to pre-check
    ($message:expr) => {
        $crate::__private_log::log(
            $crate::LogLevel::INFO,
            $message,
        );
    };
}

/// Logs an error message at `ERROR` level with optional context information.
///
/// Error messages indicate serious problems that may cause application failure
/// or unexpected behavior. ERROR level messages are always logged regardless 
/// of the configured log level.
///
/// # Context Information
/// When called without format arguments, this macro automatically includes:
/// - Source file name
/// - Line number  
/// - Module path
///
/// This context information helps with debugging and error tracking.
///
/// # Formatting
/// Supports the same formatting as `format!`:
/// - `error!("message")` - Simple message with context
/// - `error!("template {}", value)` - Formatted message without context
///
/// # Examples
/// ```rust
/// use lumelog::error;
///
/// // Simple error with automatic context (file, line, module)
/// error!("Database connection failed");
///
/// // Formatted error messages (no automatic context)
/// let file_path = "/etc/config.toml";
/// error!("Failed to open configuration file: {}", file_path);
///
/// let user_id = 42;
/// let error_code = "E001";
/// error!("User {} authentication failed with code {}", user_id, error_code);
/// ```
///
/// # Output Example
/// Both forms carry the call site — the macro always passes it.
/// ```text
/// 2026-09-23T13:58:01Z ERROR src/main.rs:45 [myapp::auth] Database connection failed
/// 2026-09-23T13:58:01Z ERROR src/config.rs:12 [myapp::config] Failed to open /etc/config.toml
/// ```
#[macro_export]
macro_rules! error {
    // Message plus fields: info!("order created"; order_id = 42)
    ($message:expr; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::ERROR) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::ERROR,
                $message,
                Some(file!()), Some(line!()), Some(module_path!()),
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message plus fields
    ($message:expr, $($arg:expr),+ ; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::ERROR) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::ERROR,
                ::std::format!($message, $($arg),+).as_str(),
                Some(file!()), Some(line!()), Some(module_path!()),
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message case
    ($message:expr, $($arg:tt)+) => {
        // The level is checked before the arguments are formatted: a dropped
        // record must not cost a string.
        if $crate::__private_log::enabled(&$crate::LogLevel::ERROR) {
            $crate::__private_log::log_with_context(
                $crate::LogLevel::ERROR,
                ::std::format!($message, $($arg)+).as_str(),
                file!(),
                line!(),
                module_path!(),
            );
        }
    };
    // Simple message case — nothing to format, so nothing to pre-check
    ($message:expr) => {
        $crate::__private_log::log_with_context(
            $crate::LogLevel::ERROR,
            $message,
            file!(),
            line!(),
            module_path!(),
        );
    };
}

/// Logs a warning message at `WARN` level.
///
/// Warning messages indicate conditions that should be addressed but don't 
/// prevent normal operation. They are logged when the configured log level
/// is `WARN` or more verbose (`INFO`, `DEBUG`, `TRACE`).
///
/// # When to Use
/// Use warnings for:
/// - Configuration issues that have fallbacks
/// - Resource constraints (low memory, disk space)
/// - Deprecated functionality usage
/// - Retry attempts before failure
/// - Performance concerns
///
/// # Formatting
/// Supports full `format!` syntax:
/// - `warn!("message")` - Simple warning message
/// - `warn!("template {}", value)` - Formatted warning with arguments
///
/// # Examples
/// ```rust
/// use lumelog::warn;
///
/// // Simple warnings
/// warn!("Configuration file not found, using defaults");
/// warn!("SSL certificate expires soon");
///
/// // Formatted warnings  
/// let disk_usage = 89;
/// warn!("Disk usage high: {}% of available space", disk_usage);
///
/// let retry_count = 3;
/// let max_retries = 5;
/// warn!("Connection failed, retry {} of {}", retry_count, max_retries);
///
/// let cache_size = 1024;
/// warn!("Cache size ({} MB) exceeds recommended limit", cache_size);
/// ```
///
/// # Output Example
/// Like `error!` and `trace!`, a warning carries the call site: knowing where
/// it fired is most of what makes it actionable.
/// ```text
/// 2026-09-23T13:58:01Z WARN src/cache.rs:71 [myapp::cache] Disk usage high: 89% of available space
/// ```
#[macro_export]
macro_rules! warn {
    // Message plus fields: info!("order created"; order_id = 42)
    ($message:expr; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::WARN) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::WARN,
                $message,
                Some(file!()), Some(line!()), Some(module_path!()),
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message plus fields
    ($message:expr, $($arg:expr),+ ; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::WARN) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::WARN,
                ::std::format!($message, $($arg),+).as_str(),
                Some(file!()), Some(line!()), Some(module_path!()),
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message case
    ($message:expr, $($arg:tt)+) => {
        // The level is checked before the arguments are formatted: a dropped
        // record must not cost a string.
        if $crate::__private_log::enabled(&$crate::LogLevel::WARN) {
            $crate::__private_log::log_with_context(
                $crate::LogLevel::WARN,
                ::std::format!($message, $($arg)+).as_str(),
                file!(),
                line!(),
                module_path!(),
            );
        }
    };
    // Simple message case — nothing to format, so nothing to pre-check
    ($message:expr) => {
        $crate::__private_log::log_with_context(
            $crate::LogLevel::WARN,
            $message,
            file!(),
            line!(),
            module_path!(),
        );
    };
}

/// Logs a debug message at `DEBUG` level.
///
/// Debug messages provide detailed information useful for troubleshooting
/// and development. They are only logged when the configured log level is
/// `DEBUG` or `TRACE`, and are automatically filtered in release builds
/// unless explicitly enabled.
///
/// # Release Build Behavior
/// In release builds, debug messages are filtered out even when `log_in_release`
/// is enabled. This prevents debug information from appearing in production logs
/// unless specifically configured.
///
/// # When to Use
/// Use debug messages for:
/// - Variable values and program state
/// - Function entry/exit points
/// - Algorithm intermediate steps
/// - Configuration details
/// - Performance measurements
///
/// # Formatting
/// Full `format!` syntax support:
/// - `debug!("message")` - Simple debug message
/// - `debug!("template {}", value)` - Formatted with arguments
/// - `debug!("state: {:?}", object)` - Debug formatting with `{:?}`
///
/// # Examples
/// ```rust
/// use lumelog::debug;
///
/// // Function tracing
/// debug!("Entering authentication handler");
/// debug!("Processing user login request");
///
/// // Variable inspection
/// let user_data = vec!["alice", "bob", "charlie"];
/// debug!("User data: {:?}", user_data);
///
/// let config_path = "/etc/myapp.conf";
/// debug!("Loading configuration from {}", config_path);
///
/// // Performance tracking
/// let start_time = std::time::Instant::now();
/// // ... some operation ...
/// debug!("Operation completed in {:?}", start_time.elapsed());
/// ```
#[macro_export]
macro_rules! debug {
    // Message plus fields: info!("order created"; order_id = 42)
    ($message:expr; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::DEBUG) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::DEBUG,
                $message,
                None, None, None,
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message plus fields
    ($message:expr, $($arg:expr),+ ; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::DEBUG) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::DEBUG,
                ::std::format!($message, $($arg),+).as_str(),
                None, None, None,
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message case
    ($message:expr, $($arg:tt)+) => {
        // The level is checked before the arguments are formatted: a dropped
        // record must not cost a string.
        if $crate::__private_log::enabled(&$crate::LogLevel::DEBUG) {
            $crate::__private_log::log(
                $crate::LogLevel::DEBUG,
                ::std::format!($message, $($arg)+).as_str(),
            );
        }
    };
    // Simple message case — nothing to format, so nothing to pre-check
    ($message:expr) => {
        $crate::__private_log::log(
            $crate::LogLevel::DEBUG,
            $message,
        );
    };
}

/// Logs a trace message at `TRACE` level with automatic context information.
///
/// Trace messages provide the most detailed logging information and are used
/// for in-depth program flow analysis. They are only logged when the configured
/// log level is `TRACE` and are automatically filtered in release builds.
///
/// # Context Information
/// When called without format arguments, this macro automatically includes:
/// - Source file name
/// - Line number
/// - Module path
///
/// This makes trace messages particularly useful for understanding exact
/// program execution paths.
///
/// # Release Build Behavior  
/// Like debug messages, trace messages are filtered out in release builds
/// even when `log_in_release` is enabled. This prevents verbose tracing
/// information from appearing in production logs.
///
/// # When to Use
/// Use trace messages for:
/// - Function entry/exit points with context
/// - Loop iterations and algorithm steps
/// - State machine transitions
/// - Performance bottleneck investigation
/// - Protocol-level debugging
/// - Memory allocation tracking
///
/// # Formatting
/// Supports `format!` syntax:
/// - `trace!("message")` - Simple message with automatic context
/// - `trace!("template {}", value)` - Formatted message without context
///
/// # Examples
/// ```rust
/// use lumelog::trace;
///
/// // Simple trace with context (file:line [module])
/// trace!("Entering critical section");
/// trace!("Lock acquired successfully");
///
/// // Formatted trace messages
/// let buffer_size = 4096;
/// trace!("Allocating buffer of {} bytes", buffer_size);
///
/// let iteration = 42;
/// let total = 100;  
/// trace!("Processing item {} of {}", iteration, total);
///
/// // State inspection
/// let connection_state = "connected";
/// trace!("Connection state changed to: {}", connection_state);
/// ```
///
/// # Output Example
/// Both forms carry the call site — the macro always passes it.
/// ```text
/// 2026-09-23T13:58:01Z TRACE src/net.rs:23 [myapp::network] Entering critical section
/// 2026-09-23T13:58:01Z TRACE src/buf.rs:88 [myapp::buffer] Allocating buffer of 4096 bytes
/// ```
#[macro_export]
macro_rules! trace {
    // Message plus fields: info!("order created"; order_id = 42)
    ($message:expr; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::TRACE) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::TRACE,
                $message,
                Some(file!()), Some(line!()), Some(module_path!()),
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message plus fields
    ($message:expr, $($arg:expr),+ ; $($key:ident = $value:expr),+ $(,)?) => {
        if $crate::__private_log::enabled(&$crate::LogLevel::TRACE) {
            $crate::__private_log::log_with_fields(
                $crate::LogLevel::TRACE,
                ::std::format!($message, $($arg),+).as_str(),
                Some(file!()), Some(line!()), Some(module_path!()),
                ::std::vec![$((::std::stringify!($key).to_string(), $value.to_string())),+],
            );
        }
    };
    // Formatted message case
    ($message:expr, $($arg:tt)+) => {
        // The level is checked before the arguments are formatted: a dropped
        // record must not cost a string.
        if $crate::__private_log::enabled(&$crate::LogLevel::TRACE) {
            $crate::__private_log::log_with_context(
                $crate::LogLevel::TRACE,
                ::std::format!($message, $($arg)+).as_str(),
                file!(),
                line!(),
                module_path!(),
            );
        }
    };
    // Simple message case — nothing to format, so nothing to pre-check
    ($message:expr) => {
        $crate::__private_log::log_with_context(
            $crate::LogLevel::TRACE,
            $message,
            file!(),
            line!(),
            module_path!(),
        );
    };
}