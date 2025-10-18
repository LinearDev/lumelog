//! # LumaLog Logging System
//!
//! A flexible logging system that supports:
//! - Multiple log levels (`INFO`, `WARN`, `ERROR`, etc.).
//! - Optional styling for console output using `colored`.
//! - File-based logging with text or JSON formats.
//!
//! ## Features
//! - Styled console logs with colors for different log levels.
//! - Configurable file-based logging.
//! - Automatic inclusion of timestamps.
//!
//! ## Usage
//! 1. Initialize the global `CONFIG` using a `ConfigBuilder`.
//! 2. Use the `log` function to log messages.
//!
//! Example:
//! ```rust
//! use lumalog::{info, error, warn, debug, trace};
//!
//! info!("This is an informational message.");
//! warn!("This is a warning.");
//! error!("This is an error: {}", "details here");
//! debug!("Debugging variable: {:?}", some_variable);
//! trace!("Tracing details.");
//! ```
use colored::Colorize;
use std::{fs::OpenOptions, io::Write};

pub use std::{
    format_args,
    time::{Duration, SystemTime},
};

use crate::{Config, FileLogger, FileLoggerCleanUpPolicy, FileLoggerFormat, LogLevel, CONFIG};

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

/// Logs a message at the specified log level.
///
/// This function checks the global configuration (`CONFIG`) to determine if the
/// log level is enabled and directs the message to the console and/or a file
/// based on the configuration.
///
/// - If logging to `std` is enabled, the log will be styled and printed to the console.
/// - If file logging is enabled, the log will be written to the specified file.
///
/// # Arguments
/// * `level` - The log level for the message.
/// * `message` - The message to be logged.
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

/// Styles a log level with colors for console output.
///
/// # Arguments
/// * `level` - The log level to be styled.
///
/// # Returns
/// A styled string representation of the log level.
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

/// Generates a styled and plain-text timestamp.
///
/// # Returns
/// A tuple of `(styled_time, plain_time)`.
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

/// Formats the log message for console and file output.
///
/// # Arguments
/// * `config_ref` - A reference to the global configuration.
/// * `level` - The log level of the message.
/// * `message` - The message to be logged.
///
/// # Returns
/// A tuple of `(styled_message, plain_message)`.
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
            //TODO: now its empty implementation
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

/// Writes a log message to a file.
///
/// # Arguments
/// * `config_ref` - The file logger configuration.
/// * `message` - The log message to write.
///
/// # Returns
/// `Ok(())` if the message was written successfully, or an error string if writing fails.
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