//! Console styling: colored level badges and timestamps.

use chrono::SecondsFormat;
use colored::Colorize;

use crate::LogLevel;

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
pub(crate) fn style_level(level: LogLevel) -> String {
    let badge = format!(" {:?} ", level);

    // `match` instead of a chain of `==`: adding a level now fails to compile
    // until it gets a colour, where the old code silently fell through to an
    // " UNKNOWN " branch that could never be reached.
    match level {
        LogLevel::ERROR => badge.on_red(),
        LogLevel::WARN => badge.on_bright_yellow(),
        LogLevel::INFO => badge.on_white(),
        LogLevel::DEBUG => badge.on_cyan(),
        LogLevel::TRACE => badge.on_bright_black(),
    }
    .to_string()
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
pub(crate) fn style_time() -> (String, String) {
    // RFC 3339 with an explicit zone, the same stamp the JSON formatter writes.
    // The previous format — `2026/09/23 13:37:04` — carried no offset at all,
    // so a line written in UTC was indistinguishable from one written in local
    // time, and reading a file next to Loki meant guessing which one it was.
    let now = chrono::Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);

    // The plain half is returned unpadded: the surrounding spaces it used to
    // carry collided with the separator the formatter joins fields with, which
    // is why every file line started with a space and had two before the level.
    (now.clone().on_bright_black().to_string(), now)
}
