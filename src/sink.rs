//! Writing log lines to disk: daily files, directory recovery and retention.

use std::fs::File;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use std::{fs::OpenOptions, io::Write};

use once_cell::sync::Lazy;

use crate::{FileLogger, FileLoggerCleanUpPolicy};


/// The day the retention sweep last ran, as `YYYY-MM-DD`.
///
/// The sweep used to run on every single line: `read_dir` over the log
/// directory plus a `metadata()` call per file, dozens of times per second on a
/// busy service. Retention is measured in days, so once per day is enough — and
/// the natural moment is when the daily file changes.
static LAST_SWEEP_DAY: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

/// The log file currently open, kept between records.
///
/// Every record used to `open`, `write` and `close` — three system calls where
/// one is enough. Nothing is buffered: a line still reaches the operating
/// system the moment it is logged, so a kill -9 loses nothing this crate was
/// holding.
static OPEN_FILE: Lazy<Mutex<Option<OpenLog>>> = Lazy::new(|| Mutex::new(None));

struct OpenLog {
    /// Which daily file the handle points at; a change means the date rolled.
    path: String,
    file: File,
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
pub(crate) fn file_log(config_ref: &FileLogger, message: &str) -> Result<(), String> {
    // Files are named by date, so the name itself marks a rotation.
    let day = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let full_path = format!("{}/{}.log", config_ref.dir_path, day);

    {
        // The lock also keeps two threads from interleaving halves of a line:
        // `write_all` is free to split a write, and `O_APPEND` only makes a
        // single call atomic.
        let mut open = OPEN_FILE.lock().unwrap_or_else(|e| e.into_inner());

        let stream = match open.as_mut() {
            // Same day, file already open — the common case, and the reason
            // this exists: no open/close per record.
            Some(stream) if stream.path == full_path => stream,
            // First record, or the date rolled over.
            _ => {
                *open = Some(OpenLog {
                    path: full_path.clone(),
                    file: open_log_file(&config_ref.dir_path, &full_path)?,
                });

                open.as_mut().expect("just opened")
            }
        };

        // `write_all`, not `write`: the latter may write fewer bytes than asked
        // and report how many — a number this code used to ignore, silently
        // truncating a line under load.
        if let Err(err) = write_line(&mut stream.file, message) {
            // The file may have been rotated away or the volume remounted
            // underneath us. Reopen once and try again before giving up.
            let mut file = open_log_file(&config_ref.dir_path, &full_path)?;
            write_line(&mut file, message).map_err(|e| format!("{} (after {})", e, err))?;

            *open = Some(OpenLog {
                path: full_path,
                file,
            });
        }
    }

    sweep_old_logs_once_a_day(config_ref, &day);

    Ok(())
}

/// Appends one line and its newline.
fn write_line(file: &mut File, message: &str) -> std::io::Result<()> {
    file.write_all(message.as_bytes())?;
    file.write_all(b"\n")
}

/// Opens the daily file for appending, recreating the directory if it vanished
/// while the service was running — someone cleaned the disk, or a volume
/// dropped out.
fn open_log_file(dir: &str, path: &str) -> Result<File, String> {
    let open = || OpenOptions::new().append(true).create(true).open(path);

    match open() {
        Ok(file) => Ok(file),
        Err(_) => {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            open().map_err(|e| e.to_string())
        }
    }
}

/// Runs the retention sweep at most once per day, on the first write of a new
/// daily file.
fn sweep_old_logs_once_a_day(config_ref: &FileLogger, day: &str) {
    if config_ref.clean_up_policy.is_none() {
        return;
    }

    let mut last = match LAST_SWEEP_DAY.lock() {
        Ok(guard) => guard,
        // A panic elsewhere must not switch retention off for good.
        Err(poisoned) => poisoned.into_inner(),
    };

    if last.as_deref() == Some(day) {
        return;
    }

    *last = Some(day.to_string());
    drop(last);

    clean_old_logs(config_ref);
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
fn clean_old_logs(config_ref: &FileLogger) {
    let dir_path = &config_ref.dir_path;

    let now = SystemTime::now();
    let retention_period = match config_ref.clean_up_policy {
        Some(FileLoggerCleanUpPolicy::DAILY) => Duration::from_secs(86400),
        Some(FileLoggerCleanUpPolicy::WEEKLY) => Duration::from_secs(604800),
        Some(FileLoggerCleanUpPolicy::MONTHLY) => Duration::from_secs(2592000),
        None => return,
    };

    if let Ok(entries) = std::fs::read_dir(dir_path) {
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

