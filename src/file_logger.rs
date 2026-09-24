//! File logging: output format, retention policy and the builder that resolves
//! them into a ready `FileLogger`.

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
///     .dir_path("logs");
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
/// ```rust,no_run
/// use lumelog::{FileLoggerBuilder, FileLoggerFormat};
/// 
/// // Basic file logging setup
/// let file_logger = FileLoggerBuilder::new()
///     .enabled(true)
///     .dir_path("app_logs")
///     .format(FileLoggerFormat::JSON);
/// 
/// // Nested path: the directory is created by build()
/// let file_logger = FileLoggerBuilder::new()
///     .dir_path("logs/app/2024")
///     .format(FileLoggerFormat::TEXT);
/// ```
#[derive(Clone, Debug)]
pub struct FileLoggerBuilder {
    /// Controls whether file logging is active. Must be set to `true` to enable file output.
    enabled: bool,
    /// Directory path where log files will be created. Nested directories are automatically created.
    /// Defaults to "logs" if `None` or empty string is provided.
    dir_path: String,
    /// Output format for log files. Can be `TEXT` (human-readable) or `JSON` (structured).
    log_format: FileLoggerFormat,
    /// Automatic cleanup policy for old log files. If `None`, files are retained indefinitely.
    clean_up_policy: Option<FileLoggerCleanUpPolicy>,
}

impl FileLoggerBuilder {
    /// Starts from the defaults: disabled, directory `logs`, `TEXT` format, no
    /// retention policy.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::FileLoggerBuilder;
    ///
    /// let logger = FileLoggerBuilder::new();
    /// ```
    pub fn new() -> FileLoggerBuilder {
        FileLoggerBuilder {
            enabled: false,
            dir_path: String::from("logs"),
            log_format: FileLoggerFormat::TEXT,
            clean_up_policy: None,
        }
    }


    /// Turns file logging on or off.
    ///
    /// Until 1.0 this had no setter and had to be assigned as a public field.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::FileLoggerBuilder;
    ///
    /// FileLoggerBuilder::new().enabled(true);
    /// ```
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the directory the daily files are written to.
    ///
    /// An empty path falls back to `logs`. The directory itself is created by
    /// [`FileLoggerBuilder::build`], not here — a setter has no business
    /// touching the disk.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::FileLoggerBuilder;
    ///
    /// FileLoggerBuilder::new().dir_path("var/log/app");
    /// ```
    pub fn dir_path(mut self, dir_path: impl Into<String>) -> Self {
        let dir_path = dir_path.into();

        self.dir_path = if dir_path.trim().is_empty() {
            String::from("logs")
        } else {
            dir_path
        };

        self
    }

    /// Chooses the file format: `TEXT` for people, `JSON` for log shippers.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::{FileLoggerBuilder, FileLoggerFormat};
    ///
    /// FileLoggerBuilder::new().format(FileLoggerFormat::JSON);
    /// ```
    pub fn format(mut self, format: FileLoggerFormat) -> Self {
        self.log_format = format;
        self
    }

    /// Sets how long old files are kept. Without it they are kept forever.
    ///
    /// The sweep runs once a day, on the first write into a new daily file.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::{FileLoggerBuilder, FileLoggerCleanUpPolicy};
    ///
    /// FileLoggerBuilder::new().retention(FileLoggerCleanUpPolicy::WEEKLY);
    /// ```
    pub fn retention(mut self, policy: FileLoggerCleanUpPolicy) -> Self {
        self.clean_up_policy = Some(policy);
        self
    }

    /// Resolves the builder, creating the log directory when file logging is on.
    ///
    /// # Errors
    /// Returns `Err` when the directory cannot be created — an unusable path
    /// must surface at startup, not as a message on every log line.
    pub fn build(self) -> Result<FileLogger, String> {
        // The directory is created here rather than on the first write so an
        // unusable path surfaces where the application already handles
        // initialization failures.
        if self.enabled {
            std::fs::create_dir_all(&self.dir_path).map_err(|e| {
                format!("Can not create log directory `{}`: {}", self.dir_path, e)
            })?;
        }

        Ok(FileLogger {
            enabled: self.enabled,
            dir_path: self.dir_path,
            log_format: self.log_format,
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
    pub(crate) enabled: bool,
    /// Resolved directory path where log files will be created.
    pub(crate) dir_path: String,
    /// Output format for log entries (TEXT or JSON).
    pub(crate) log_format: FileLoggerFormat,
    /// Optional policy for automatic cleanup of old log files.
    pub(crate) clean_up_policy: Option<FileLoggerCleanUpPolicy>,}
