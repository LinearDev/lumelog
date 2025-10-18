# 🌟 LumeLog

[![Crates.io](https://img.shields.io/crates/v/lumelog.svg)](https://crates.io/crates/lumelog)
[![Documentation](https://docs.rs/lumelog/badge.svg)](https://docs.rs/lumelog)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

LumeLog is a lightweight, flexible, and configurable logging library for Rust. It supports different log levels, runtime configuration, and styled log outputs, making it suitable for both development and production environments.

**Key Highlights:**
- 🎨 **Styled Console Output** with color-coded log levels
- 📁 **File Logging** support with JSON and text formats  
- ⚙️ **Runtime Configuration** without recompilation
- 🔒 **Thread-Safe** with OnceCell for global configuration
- 🧪 **Comprehensive Test Suite** with 28+ integration tests
- 🛠️ **Developer-Friendly** with included Makefile for common tasks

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
lumelog = "0.1.5"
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
    .log_level(Some(LogLevel::DEBUG)) // Log all messages down to DEBUG
    .build()
    .unwrap();
```

### File Logging
Enable file logging and specify a path and format:

```rust
use lumelog::{FileLoggerBuilder, FileLoggerFormat};

let config = ConfigBuilder::new()
    .file_logger_config(Some(
        FileLoggerBuilder::new()
        .path("./app.log".to_string())       // Specify log file path
        .log_format(FileLoggerFormat::TEXT)  // Set file format to JSON
    ))
    .build()
    .unwrap();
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
ConfigBuilder{
    log_level: Some(lumelog::LogLevel::INFO),     // Log level for the logger.
    log_in_release: true,                         // Enables or disables logging in release mode.
    log_with_time: Some(true),                    // Enables or disables time-stamping in logs.
    std: true,                                    // Enables or disables standard output logging.
    file_logger_config: Some(FileLoggerBuilder{   // Configuration for file-based logging.,
        enabled: true,                            // Enables or disables file-based logging.
        path: Some("./my_app.log".to_string()),   // Path to the log file.
        log_format: Some(FileLoggerFormat::TEXT), // Format of the log file.
    })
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
```rust
// Text format (default)
2023-10-18 14:30:25 INFO User login successful

// JSON format  
{"timestamp":"2023-10-18T14:30:25Z","level":"INFO","message":"User login successful"}
```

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
// Solution: Ensure file logger is enabled
let mut file_logger = FileLoggerBuilder::new();
file_logger.enabled = true;  // Don't forget this!
file_logger = file_logger.path("app.log".to_string());
```

**Q: Configuration can't be changed after first setup**
```
This is expected behavior! LumeLog uses OnceCell for thread-safe 
single initialization. The configuration is global and immutable 
after the first call to .build().
```

## 🧪 Testing

LumeLog comes with a comprehensive test suite that ensures reliability and correctness across all features.

### Running Tests

The project includes 28+ integration tests covering:
- ✅ All logging macros (`info!`, `warn!`, `error!`, `debug!`, `trace!`)
- ✅ Configuration builder patterns
- ✅ File logging with different formats
- ✅ Log level filtering
- ✅ OnceCell single initialization behavior
- ✅ Thread safety and global state management
- ✅ Error handling and edge cases

**Run tests using the Makefile:**
```bash
make test                 # Run all tests (sequential for OnceCell safety)
make test-verbose         # Run tests with detailed output
make test-integration     # Run integration tests only
make test-coverage        # Generate coverage report (requires cargo-tarpaulin)
```

**Or use cargo directly:**
```bash
cargo test --test main -- --test-threads=1
```

> **Note:** Tests are run with `--test-threads=1` to ensure proper OnceCell behavior testing, as the global CONFIG can only be initialized once per process.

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

## 📈 Recent Updates (v0.1.5)

### 🆕 What's New
- **Comprehensive Test Suite**: Added 28+ integration tests covering all library functionality
- **Development Makefile**: Included a feature-rich Makefile with 30+ commands for development workflow
- **Enhanced Documentation**: Improved README with detailed usage examples and development guides
- **Thread Safety Testing**: Verified OnceCell behavior and global configuration management
- **CI/CD Ready**: Pre-commit hooks and CI check commands for automated testing

### 🔧 Testing Infrastructure
- **Sequential Test Execution**: Tests run with single thread to properly test OnceCell behavior
- **File I/O Testing**: Temporary log files created and validated during tests
- **Error Handling**: Comprehensive testing of edge cases and error conditions
- **Behavior Verification**: Tests ensure single initialization constraint is enforced
- **Cross-Platform**: Tests work on all supported Rust platforms

### 🛠️ Developer Experience  
- **Rich Makefile**: Color-coded output, organized command sections, and helpful aliases
- **Quick Commands**: Single-letter aliases (`make t` for test, `make b` for build)
- **Documentation Generation**: Automated doc building and opening
- **Dependency Management**: Automated installation of development tools
- **Git Integration**: Built-in git status and commit validation commands

## 🤝 Contributing

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Run tests and checks: `make pre-commit`
4. Commit your changes (`git commit -m 'Add amazing feature'`)
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

## � Project Stats

| Metric | Value |
|--------|-------|
| **Lines of Code** | ~600+ |
| **Test Coverage** | 28+ integration tests |
| **Makefile Commands** | 30+ development commands |
| **Dependencies** | 3 (minimal footprint) |
| **Rust Edition** | 2021 |
| **MSRV** | 1.56+ |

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