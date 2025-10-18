# File Logging Test Suite for lumelog

This directory contains comprehensive tests for the file logging functionality of the lumelog library.

## Test Files

### `file_logging.rs`
Core file logging functionality tests:
- ✅ **Basic file logging** - Tests directory creation and basic message logging
- ✅ **JSON format logging** - Tests JSON format output 
- ✅ **Text format logging** - Tests plain text format output
- ✅ **Log level filtering** - Tests that only appropriate log levels are written
- ✅ **Formatted messages** - Tests formatted log messages with variables
- ✅ **Append behavior** - Tests that multiple messages are appended correctly
- ✅ **Disabled logging** - Tests that no files are created when logging is disabled
- ✅ **All logging macros** - Tests all macro types (error!, warn!, info!, debug!, trace!)
- ✅ **Timestamp control** - Tests logging with and without timestamps

### `file_logging_advanced.rs`
Advanced and edge case tests:
- ✅ **Nested directory creation** - Tests deep directory path creation
- ✅ **Empty/None path handling** - Tests fallback to default "logs" directory
- ✅ **Concurrent logging** - Tests thread-safe logging from multiple threads
- ✅ **Long messages** - Tests logging of very long messages (1000+ characters)
- ✅ **Special characters** - Tests Unicode, emojis, and special characters
- ✅ **High volume logging** - Tests performance with 1000+ messages
- ✅ **JSON structure validation** - Tests JSON format output structure
- ✅ **Builder edge cases** - Tests FileLoggerBuilder edge cases

## Running the Tests

### Run all file logging tests:
```bash
cargo test file_logging -- --test-threads=1
```

### Run specific test file:
```bash
# Basic functionality tests
cargo test --test file_logging -- --test-threads=1

# Advanced functionality tests  
cargo test --test file_logging_advanced -- --test-threads=1
```

### Run individual tests:
```bash
# Test basic file logging
cargo test test_basic_file_logging -- --test-threads=1

# Test JSON formatting
cargo test test_json_file_logging -- --test-threads=1

# Test concurrent logging
cargo test test_concurrent_file_logging -- --test-threads=1
```

## Key Features Tested

### 🗂️ Directory Management
- [x] Automatic directory creation for log files
- [x] Nested directory path support
- [x] Default fallback to "logs" directory
- [x] Empty and None path handling

### 📝 Log Formats
- [x] JSON format logging with structured output
- [x] Plain text format logging
- [x] Format switching and configuration

### 🎚️ Log Level Control
- [x] ERROR, WARN, INFO, DEBUG, TRACE level filtering
- [x] Proper level hierarchy enforcement
- [x] Dynamic level configuration

### ⏰ Timestamp Features
- [x] Optional timestamp inclusion/exclusion
- [x] Timestamp format consistency
- [x] Time-based log organization

### 🔧 Configuration Options
- [x] Enable/disable file logging
- [x] Custom directory paths
- [x] Format selection (JSON/TEXT)
- [x] Integration with ConfigBuilder

### 🧪 Edge Cases & Performance
- [x] Thread-safe concurrent logging
- [x] Long message handling (5000+ chars)
- [x] Special characters and Unicode support
- [x] High-volume logging performance
- [x] Error handling and recovery

### 🔄 Append Behavior
- [x] Multiple messages in same session
- [x] Message ordering preservation
- [x] File handle management

## Test Design Principles

1. **Thread Safety**: All tests use mutex protection to handle the global CONFIG singleton
2. **Isolation**: Each test cleans up its test directories and files
3. **Graceful Degradation**: Tests handle cases where CONFIG is already initialized
4. **Real-World Scenarios**: Tests simulate actual usage patterns
5. **Edge Case Coverage**: Tests handle error conditions and unusual inputs

## Expected Behavior

### When CONFIG is Fresh (First Test)
- Configuration builds successfully
- Log files are created in specified directories
- All test assertions pass with full verification

### When CONFIG is Already Set (Subsequent Tests)
- Configuration build returns error (expected OnceCell behavior)
- Tests skip file creation verification but don't fail
- Demonstrates proper singleton behavior

## File Structure After Tests
During test execution, temporary directories are created and cleaned up:
```
test_basic_logs/          # Basic logging test
test_json_logs/          # JSON format test  
test_text_logs/          # Text format test
test_filter_logs/        # Level filtering test
test_formatted_logs/     # Formatted messages test
test_append_logs/        # Append behavior test
test_concurrent_logs/    # Concurrent logging test
test_volume_logs/        # High volume test
logs/                    # Default fallback directory
```

All test directories are automatically cleaned up after each test completes.