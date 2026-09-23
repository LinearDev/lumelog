//! Log levels and their ordering.

use std::str::FromStr;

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
