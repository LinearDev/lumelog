# 🌟 LumeLog

[![Crates.io](https://img.shields.io/crates/v/lumelog.svg)](https://crates.io/crates/lumelog)
[![Documentation](https://docs.rs/lumelog/badge.svg)](https://docs.rs/lumelog)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

LumeLog is a lightweight, flexible, and configurable logging library for Rust. It supports different log levels, runtime configuration, and styled log outputs, making it suitable for both development and production environments.

**Key Highlights:**
- 🎨 **Styled Console Output** with color-coded log levels
- 📁 **File Logging** support with JSON and text formats plus automatic directory creation
- ⚙️ **Runtime Configuration** without recompilation
- 🔒 **Thread-Safe** with OnceCell for global configuration
- 🧪 **Comprehensive Test Suite** with 40+ integration tests across multiple test files
- 🛠️ **Developer-Friendly** with included Makefile for common tasks
- 🗂️ **Smart Directory Management** with automatic nested directory creation

## 📚 Table of Contents

- [Features](#features)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Configuration](#configuration)
  - [Log Levels](#log-levels)
  - [File Logging](#file-logging)
  - [Logging Macros](#logging-macros)
  - [Full Config Settings](#full-config-struct-settings)
- [Build Mode Detection](#build-mode-detection)
- [Architecture](#️-architecture)
- [Testing](#-testing)
- [Development](#️-development)
- [Recent Updates](#-recent-updates-v015)
- [Contributing](#-contributing)
- [License](#-license)

## Features
- **Log Levels**: Supports `ERROR`, `WARN`, `INFO`, `DEBUG`, and `TRACE`.
- **Styled Output**: Provides color-coded logs for enhanced readability.
- **File Logging**: Optionally logs messages to a file in text or JSON format.
- **Runtime Configuration**: Configure logging behavior without recompiling.
- **Build Mode Detection**: Automatically adjusts logging for debug or release builds.

## Installation

Add `lumelog` to your `Cargo.toml`:

```toml
[dependencies]
lumelog = "1.0"
```

Then, include it in your code:

```rust
use lumelog::{info, warn, error, ConfigBuilder, LogLevel};
```

## Quick Start
Here’s a basic example to get started:

```rust
use lumelog::{info, error, warn, debug, ConfigBuilder, LogLevel};

fn main() {
    // Configure LumeLog
    let config = ConfigBuilder::new().build().unwrap();

    // Example log messages
    info!("This is an informational message");
    warn!("This is a warning!");
    error!("This is an error!");

    //Example with variables
    let test_var = "some data to test"
    debug!("This is debug variable value: {}", test_var)
}
```

## Configuration
You can customize LumeLog using the ConfigBuilder. Here’s what you can configure:

### Log Levels
- ERROR
- WARN
- INFO
- DEBUG
- TRACE

Example:
```rust
let config = ConfigBuilder::new()
    .level(LogLevel::DEBUG) // Log all messages down to DEBUG
    .build()
    .unwrap();
```

### File Logging
Enable file logging with automatic directory creation and specify format:

```rust
use lumelog::{FileLoggerBuilder, FileLoggerFormat};

let file_logger = FileLoggerBuilder::new()
    .enabled(true)
    .dir_path("logs")      // Specify directory (creates if needed)
    .format(FileLoggerFormat::JSON);     // Set file format to JSON

let config = ConfigBuilder::new()
    .file_logger(file_logger)
    .build()
    .unwrap();
```

#### Advanced File Logging Examples
```rust
// Nested directory creation (automatically created)
let file_logger = FileLoggerBuilder::new()
    .dir_path("app/logs/2024")
    .format(FileLoggerFormat::TEXT);

// Default directory (uses "logs" if not specified)
let file_logger = FileLoggerBuilder::new()
    .dir_path(None)  // Defaults to "logs" directory
    .format(FileLoggerFormat::JSON);
```

### Logging Macros
LumeLog provides easy-to-use macros for logging messages at various levels:

- info!: Logs informational messages.
- warn!: Logs warnings.
- error!: Logs errors.
- debug!: Logs debug messages.
- trace!: Logs trace-level messages.

Example:
```rust
info!("User {} has logged in", "Alice");
warn!("Memory usage is high: {}%", 90);
error!("Failed to save data: {}", "Disk full");
```

### Full config struct settings
```rust
let file_logger = FileLoggerBuilder::new()
    .enabled(true)
    .dir_path("app_logs")          // Directory for log files
    .format(FileLoggerFormat::TEXT);             // Format of the log files

ConfigBuilder{
    log_level: Some(lumelog::LogLevel::INFO),        // Log level for the logger.
    log_in_release: true,                            // Enables or disables logging in release mode.
    log_with_time: Some(true),                       // Enables or disables time-stamping in logs.
    std: true,                                       // Enables or disables standard output logging.
    file_logger_config: Some(file_logger),           // Configuration for file-based logging.
}
```

## Build Mode Detection
LumeLog automatically detects build mode (debug or release) and adjusts logging behavior accordingly. You can override this behavior using the log_in_release configuration.

!NOTE: If `log_in_release` is enabled, trace and debug messages will not be logged.

## 🏗️ Architecture

LumeLog is designed with performance and flexibility in mind:

### Core Components
- **`LogLevel`**: Enum defining log severity levels with proper ordering
- **`Config`**: Global configuration managed by OnceCell for thread-safe single initialization  
- **`FileLogger`**: Configurable file output with multiple format support
- **Macros**: Zero-cost abstractions for logging with compile-time optimization

### Thread Safety
- **OnceCell**: Ensures global configuration is set exactly once
- **Atomic Operations**: Thread-safe access to configuration
- **No Locks**: Runtime logging operations are lock-free for performance

### Performance Characteristics
- **Zero Runtime Cost**: Logging calls are no-ops when disabled at compile time
- **Minimal Allocations**: Efficient string formatting and I/O operations
- **Conditional Compilation**: Debug vs release mode optimizations

### File Format Support

Files are named by UTC date — `logs/2026-09-23.log` — whichever format is set.

```text
// TEXT: one line per record, timestamps in RFC 3339
2026-09-23T14:07:29Z INFO service started on port 8080
2026-09-23T14:07:29Z ERROR src/upstream.rs:53 [app::upstream] connection reset
```

```json
// JSON: one object per record. `file`, `line` and `module` are present when
// the macro captures them — error!, warn! and trace! do.
{"time":"2026-09-23T14:07:29Z","level":"INFO","message":"service started on port 8080"}
{"time":"2026-09-23T14:07:29Z","level":"ERROR","message":"connection reset","file":"src/upstream.rs","line":53,"module":"app::upstream"}
```

A message containing a newline stays one record in JSON: the newline is escaped
rather than written raw, so a log shipper still reads one line as one record.

### Per-record fields

A record can carry its own pairs, after a semicolon:

```rust
info!("order created"; order_id = 42, user_id = user.id);
info!("user {} paid {}", user.id, amount; order_id = 42);
```

```json
{"time":"2026-09-23T14:07:29Z","level":"INFO","message":"order created","order_id":"42","user_id":"u-7"}
```

Values are anything that implements `Display`, and they are rendered only after
the level check. Where a key appears both here and in the context provider, the
call site wins — the record knows more about itself than a process-wide closure.

### Capturing the `log` crate

Most of the ecosystem — actix, reqwest, hyper, database drivers — writes through
the `log` facade. Without a logger installed those records go nowhere:

```toml
lumelog = { version = "1.0", features = ["log"] }
```

```rust
ConfigBuilder::new().build().expect("Failed to initialize logging");
lumelog::capture_log_crate().expect("no other logger installed");
```

From then on a warning from a dependency lands in the same file, with the same
format and context, and pointing at its own source file and line.

### Writing as a stream

The log file is opened once and kept open: a record costs a single `write`,
where it used to cost `open`, `write` and `close`. Nothing is buffered inside
the crate — the line reaches the operating system the moment it is logged, so a
`kill -9` loses nothing this crate was holding, and memory use does not depend
on how much you log.

The handle is reopened when the date rolls over into a new daily file, and once
more if a write fails — a volume remounted underneath a running service should
not mean logging stops until a restart.

### Contextual fields

Register a provider and every record carries the pairs it returns — as
top-level fields in JSON, appended `key=value` to the text line:

```rust
lumelog::set_context_provider(Box::new(|| {
    vec![("request_id".to_string(), current_request_id())]
}))
.expect("no provider registered yet");
```

```json
{"time":"2026-09-23T14:07:29Z","level":"INFO","message":"request finished","request_id":"7f3c"}
```

The closure runs once per record that passes the level check, so keep it cheap.
Keys the formatter writes itself (`time`, `level`, `message`, `file`, `line`,
`module`) are skipped. A provider that logs will not recurse — the inner record
is written without context.

### Directory Management Features
- **Creation on build**: nested directories are created by `FileLoggerBuilder::build()`, which returns `Err` if the path is unusable — so an unwritable directory surfaces at startup instead of once per log line
- **Fallback Handling**: Empty or None paths default to "logs" directory
- **Date-Based Files**: Log files include timestamps for organization
- **Cross-Platform**: Works on Windows, macOS, and Linux file systems
- **Permission Handling**: Graceful handling of permission errors

## 🎨 Console Output Examples

LumeLog provides beautifully styled console output:

```
 ERROR  Critical system failure detected
 WARN   High memory usage: 89%
 INFO   Application started successfully  
 DEBUG  Processing user request: /api/users
 TRACE  Database query executed in 12ms
```

Each level has its own distinct color scheme for quick visual identification.

## 🔧 Troubleshooting

### Common Issues

**Q: Tests fail with "OnceCell already initialized" error**
```bash
# Solution: Run tests sequentially
make test
# OR
cargo test --test main -- --test-threads=1
```

**Q: Logs not appearing in release mode**
```rust
// Solution: Enable release logging
ConfigBuilder::new()
    .log_in_release(true)  // Enable this flag
    .build()
    .unwrap();
```

**Q: File logging not working**
```rust
// Solution: Ensure file logger is enabled and directory is specified
let mut file_logger = FileLoggerBuilder::new();
.enabled(true)  // Don't forget this!
file_logger = file_logger.dir_path("logs");
```

**Q: Configuration can't be changed after first setup**
```
This is expected behavior! LumeLog uses OnceCell for thread-safe 
single initialization. The configuration is global and immutable 
after the first call to .build().
```

## 🧪 Testing

LumeLog comes with a comprehensive test suite that ensures reliability and correctness across all features.

### Test Suite Organization

The project includes **40+ integration tests** organized across multiple test files:

#### **`tests/main.rs`** - Core API Tests (21 tests)
- ✅ OnceCell single initialization behavior
- ✅ Configuration builder patterns and validation  
- ✅ Log level enumeration and ordering
- ✅ File logger builder API testing
- ✅ All logging macro functionality
- ✅ Thread safety and global state management

#### **`tests/file_logging.rs`** - File Logging Tests (10 tests)  
- ✅ Basic file logging with directory creation
- ✅ JSON and TEXT format validation
- ✅ Log level filtering in file output
- ✅ Formatted message interpolation
- ✅ Append behavior and message ordering
- ✅ Timestamp control (with/without timestamps)
- ✅ Disabled file logging behavior

#### **`tests/file_logging_advanced.rs`** - Advanced Tests (9 tests)
- ✅ Nested directory creation (`logs/nested/deep/directory`)
- ✅ Concurrent logging thread safety (5 threads × 10 messages)
- ✅ High-volume logging performance (1000+ messages)
- ✅ Long message handling (5000+ character strings)
- ✅ Special characters and Unicode support (🚀 こんにちは α β)
- ✅ Empty/None path handling with fallback behavior
- ✅ JSON structure validation
- ✅ FileLoggerBuilder edge cases and method chaining

### Running Tests

**Run tests using the Makefile:**
```bash
make test                 # Run all 40+ tests (sequential for OnceCell safety)
make test-verbose         # Run tests with detailed output
make test-integration     # Run integration tests only
make test-coverage        # Generate coverage report (requires cargo-tarpaulin)
```

**Or use cargo directly:**
```bash
# Run all tests
cargo test -- --test-threads=1

# Run specific test files
cargo test --test main -- --test-threads=1                    # Core API tests
cargo test --test file_logging -- --test-threads=1            # File logging tests  
cargo test --test file_logging_advanced -- --test-threads=1   # Advanced file tests
```

> **Note:** Tests are run with `--test-threads=1` to ensure proper OnceCell behavior testing, as the global CONFIG can only be initialized once per process.

### Test File Organization
```
tests/
├── main.rs                    # Core API and configuration tests (21 tests)
├── file_logging.rs           # Basic file logging functionality (10 tests) 
├── file_logging_advanced.rs  # Advanced scenarios and edge cases (9 tests)
└── README.md                 # Test documentation and usage guide
```

Each test file is self-contained with proper setup, execution, and cleanup phases.

## 🛠️ Development

This project includes a comprehensive Makefile with useful development commands:

### Quick Commands
```bash
make help                 # Show all available commands
make build               # Build in debug mode
make build-release       # Build in release mode
make test                # Run tests
make fmt                 # Format code
make clippy              # Run linter
make clean               # Clean build artifacts
```

### Development Workflow
```bash
make pre-commit          # Run all pre-commit checks (format, lint, test)
make ci-check           # Run CI pipeline checks
make release-check      # Full release validation
```

### Documentation
```bash
make doc                # Generate documentation
make doc-open           # Generate and open docs in browser
```

### Maintenance
```bash
make deps               # Install development dependencies
make update             # Update dependencies  
make audit              # Security audit
make info               # Show project information
```

## 📈 What's new in 1.0.0

### Added
- **Per-record fields**: `info!("order created"; order_id = 42)` — key/value pairs for a single record, next to the global ones.
- **`log` facade bridge** behind the `log` feature: records written by dependencies stop disappearing.
- **Streaming writes**: the log file stays open, so a record is one `write` instead of `open`/`write`/`close`. Nothing is buffered, so nothing is lost on a hard kill.
- **`set_context_provider`**: attach key/value pairs — a trace id, a request id — to every record without touching a single call site.
- **Real JSON output**: `FileLoggerFormat::JSON` used to emit the same text as `TEXT`. It now writes one object per record, with hand-written RFC 8259 escaping and no extra dependency.
- **Call site in `warn!`**: alongside `error!` and `trace!`.

### Changed
- **Timestamps are RFC 3339** (`2026-09-23T14:07:29Z`) instead of `2026/09/23 14:07:29`, which carried no zone at all.
- **`dir_path()` no longer touches the disk.** The directory is created by `build()`, which reports failure instead of swallowing it.
- **`ConfigBuilder::build()` returns `Err` on a repeated initialization** rather than panicking on a race between two threads.

### Fixed
- A short write could silently truncate a line (`write` instead of `write_all`).
- The retention sweep scanned the log directory on *every* record; it now runs once a day.
- Macros formatted their arguments before checking the level, so a dropped record still paid for its string.

## 🤝 Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Run tests and checks: `make pre-commit`
4. Commit your changes (`git commit -m 'Add amazing feature'`)
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

## 📊 Project Stats

| Metric | Value |
|--------|-------|
| **Lines of Code** | ~800+ |
| **Test Coverage** | 40+ integration tests across 3 files |
| **Makefile Commands** | 30+ development commands |
| **Dependencies** | 3 (minimal footprint) |
| **Rust Edition** | 2021 |
| **MSRV** | 1.56+ |
| **Test Categories** | Core API (21) + File Logging (19) |

## 🔗 Links

- 📦 [Crates.io](https://crates.io/crates/lumelog)
- 📖 [Documentation](https://docs.rs/lumelog)
- 🐙 [GitHub Repository](https://github.com/LinearDev/lumelog)
- 🐛 [Issue Tracker](https://github.com/LinearDev/lumelog/issues)

## 🙏 Acknowledgments

- Built with ❤️ by [Kyrylenko Yevhen](mailto:ceo@lineardev.net)
- Inspired by the need for simple, effective logging in Rust
- Thanks to the Rust community for excellent crates: `chrono`, `colored`, `once_cell`

---

<div align="center">

**If LumeLog helps your project, consider giving it a ⭐ on GitHub!**

Made with 🦀 and ☕ by [LinearDev](https://github.com/LinearDev)

</div>

## �📄 License
LumeLog is dual-licensed under the MIT or Apache 2.0 license. See LICENSE-MIT or LICENSE-APACHE for details.