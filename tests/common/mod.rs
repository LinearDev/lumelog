//! Shared helpers for the integration tests.

use std::fs;

/// Removes a log directory when it goes out of scope — including when the test
/// fails on an assertion.
///
/// Cleanup used to be the last line of every test, so any failing test left its
/// directory behind; that is how eight of them piled up in the repository root.
/// `Drop` also runs while the stack unwinds, so cleanup no longer depends on
/// the test reaching its end.
///
/// # Examples
/// ```ignore
/// let _logs = TempLogDir::new("test_basic_logs");
/// // ... the test writes logs into that directory ...
/// // the directory disappears on its own, whatever the outcome
/// ```
pub struct TempLogDir(&'static str);

impl TempLogDir {
    /// Starts from a clean directory, removing whatever a previous run left.
    pub fn new(path: &'static str) -> Self {
        let _ = fs::remove_dir_all(path);
        Self(path)
    }
}

impl Drop for TempLogDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0);
    }
}
