//! Global configuration: the builder, the resolved `Config`, and the one-time
//! initialization of the crate-wide instance.

use crate::file_logger::{FileLogger, FileLoggerBuilder};
use crate::level::LogLevel;
use crate::CONFIG;


#[derive(Clone, Debug)]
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
/// ```rust,no_run
/// use lumelog::{ConfigBuilder, LogLevel, FileLoggerBuilder, FileLoggerFormat};
/// 
/// // Configuration with file logging
/// let file_logger = FileLoggerBuilder::new()
///     .enabled(true)
///     .dir_path("logs")
///     .format(FileLoggerFormat::JSON);
/// 
/// ConfigBuilder::new()
///     .level(LogLevel::DEBUG)
///     .with_time(true)
///     .console(true)
///     .file_logger(file_logger)
///     .build()
///     .expect("Failed to initialize logging");
/// ```
pub struct ConfigBuilder {
    /// Minimum log level that will be processed. Messages below this level are ignored.
    log_level: LogLevel,
    /// Whether logging should be active in release builds. Debug/trace messages are 
    /// still filtered in release mode even when this is `true`.
    log_in_release: bool,
    /// Whether to include timestamps in log output. Affects both console and file output.
    log_with_time: bool,
    /// Whether to output log messages to standard output (console). Can be disabled
    /// for file-only logging or when integrating with other output systems.
    std: bool,
    /// Optional file logging configuration. If `None`, no file logging will occur.
    file_logger_config: Option<FileLoggerBuilder>,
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
    pub(crate) log_level: LogLevel,
    /// Whether logging is enabled in release builds.
    pub(crate) log_in_release: bool,
    /// Whether timestamps are included in log output.
    pub(crate) log_with_time: bool,
    /// Whether log messages are written to standard output.
    pub(crate) std: bool,
    /// Configuration for file-based logging operations.
    pub(crate) file_logger_config: FileLogger,
}

impl ConfigBuilder {
    /// Starts from the defaults: `INFO`, timestamps on, console on, file
    /// logging off, release logging off.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::{ConfigBuilder, LogLevel};
    ///
    /// ConfigBuilder::new()
    ///     .level(LogLevel::DEBUG)
    ///     .console(false)
    ///     .build()
    ///     .expect("Failed to initialize logging");
    ///
    /// // A second initialization returns Err instead of panicking
    /// assert!(ConfigBuilder::new().build().is_err());
    /// ```
    pub fn new() -> ConfigBuilder {
        ConfigBuilder {
            log_level: LogLevel::INFO,
            log_in_release: false,
            log_with_time: true,
            std: true,
            file_logger_config: None,
        }
    }

    /// Sets the lowest level that is still logged.
    ///
    /// The order is `ERROR < WARN < INFO < DEBUG < TRACE`, so `WARN` keeps
    /// warnings and errors and drops the rest.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::{ConfigBuilder, LogLevel};
    ///
    /// ConfigBuilder::new().level(LogLevel::WARN);
    /// ```
    pub fn level(mut self, level: LogLevel) -> Self {
        self.log_level = level;
        self
    }

    /// Controls whether a timestamp is written with each record.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::ConfigBuilder;
    ///
    /// ConfigBuilder::new().with_time(false);
    /// ```
    pub fn with_time(mut self, with_time: bool) -> Self {
        self.log_with_time = with_time;
        self
    }

    /// Controls console output.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::ConfigBuilder;
    ///
    /// // File only, nothing on stdout
    /// ConfigBuilder::new().console(false);
    /// ```
    pub fn console(mut self, console: bool) -> Self {
        self.std = console;
        self
    }

    /// Controls logging in release builds.
    ///
    /// Off by default: a release build stays silent unless asked otherwise.
    /// When on, `DEBUG` and `TRACE` are still dropped — they belong to
    /// development.
    ///
    /// Until 1.0 this had no setter at all and could only be reached by
    /// building the struct literally, which skipped every default the builder
    /// applies.
    ///
    /// # Examples
    /// ```rust
    /// use lumelog::ConfigBuilder;
    ///
    /// ConfigBuilder::new().in_release(true);
    /// ```
    pub fn in_release(mut self, in_release: bool) -> Self {
        self.log_in_release = in_release;
        self
    }

    /// Attaches file logging.
    ///
    /// # Examples
    /// ```rust,no_run
    /// use lumelog::{ConfigBuilder, FileLoggerBuilder, FileLoggerFormat};
    ///
    /// ConfigBuilder::new()
    ///     .file_logger(
    ///         FileLoggerBuilder::new()
    ///             .enabled(true)
    ///             .dir_path("logs")
    ///             .format(FileLoggerFormat::JSON),
    ///     )
    ///     .build()
    ///     .expect("Failed to initialize logging");
    /// ```
    pub fn file_logger(mut self, file_logger: FileLoggerBuilder) -> Self {
        self.file_logger_config = Some(file_logger);
        self
    }

    /// # Panics
    /// Never panics. A repeated initialization — including a race between
    /// two threads — returns `Err`: the atomic `OnceCell::set` decides which
    /// caller won.
    pub fn build(self) -> Result<(), String> {
        if CONFIG.get().is_some() {
            return Err(String::from("Config can be initialized only once."));
        }

        let config: Config = Config {
            log_level: self.log_level,
            log_in_release: self.log_in_release,
            log_with_time: self.log_with_time,
            std: self.std,
            // `?` rather than `unwrap`: an unusable log directory is an
            // initialization failure, and the caller must receive it as `Err`.
            file_logger_config: match self.file_logger_config {
                    Some(builder) => builder.build()?,
                    None => FileLoggerBuilder::new().build()?,
                },
        };

        // `set` is atomic, so it decides which caller came first. The check
        // above is a fast path and nothing more: between it and the write
        // another thread could already have set the config, and `unwrap` used
        // to crash the process where this method's contract promises `Err`.
        CONFIG
            .set(config)
            .map_err(|_| String::from("Config can be initialized only once."))?;


        Ok(())
    }
}
