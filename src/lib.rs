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
//!     .level(LogLevel::INFO)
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
//! ```rust,no_run
//! use lumelog::{ConfigBuilder, FileLoggerBuilder, FileLoggerFormat};
//! 
//! let file_logger = FileLoggerBuilder::new()
//!     .enabled(true)
//!     .dir_path("app_logs")
//!     .format(FileLoggerFormat::JSON);
//! 
//! ConfigBuilder::new()
//!     .file_logger(file_logger)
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

use once_cell::sync::OnceCell;

#[macro_use]
mod macros;

#[doc(hidden)]
pub mod __private_log;

mod config;
mod context;
mod file_logger;
mod formatter;
mod level;
#[cfg(feature = "log")]
mod log_bridge;
mod sink;
mod style;

pub use config::{Config, ConfigBuilder};
pub use context::{set_context_provider, ContextProvider};
pub use file_logger::{FileLogger, FileLoggerBuilder, FileLoggerCleanUpPolicy, FileLoggerFormat};
pub use level::LogLevel;
#[cfg(feature = "log")]
pub use log_bridge::capture_log_crate;

/// Global configuration instance managed by OnceCell for thread-safe initialization.
///
/// This static configuration can only be set once during the application's lifetime,
/// ensuring consistent logging behavior across all threads. Once initialized via
/// `ConfigBuilder::build()`, the configuration cannot be changed.
static CONFIG: OnceCell<Config> = OnceCell::new();
