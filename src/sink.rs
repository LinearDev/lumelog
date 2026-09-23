//! Writing log lines to disk: daily files, directory recovery and retention.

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
    let log_dir = &config_ref.dir_path;
    let full_path = format!("{}/{}.log", log_dir, day);

    let open = || {
        OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .read(true)
            .open(&full_path)
    };

    let mut file = match open() {
        Ok(f) => f,
        Err(_) => {
            // The directory may have vanished while the service was running:
            // someone cleaned the disk, or a volume dropped out. Recreate it
            // and retry once so logging resumes without a restart.
            std::fs::create_dir_all(log_dir).map_err(|e| e.to_string())?;
            open().map_err(|e| e.to_string())?
        }
    };

    // `write_all`, not `write`: the latter may write fewer bytes than asked and
    // report how many — a number this code used to ignore, silently truncating
    // a line under load.
    file.write_all(message.as_bytes()).map_err(|e| e.to_string())?;
    file.write_all(b"\n").map_err(|e| e.to_string())?;

    sweep_old_logs_once_a_day(config_ref, &day);

    Ok(())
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
