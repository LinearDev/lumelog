//! Checks that the tests clean up after themselves whatever their outcome.

use std::fs;
use std::path::Path;

mod common;

/// The reason the guard exists: cleanup used to be the last line of a test, so
/// a failing test left its directory in the repository root.
#[test]
fn test_temp_log_dir_removes_directory_after_panic() {
    let dir = "test_guard_panic_logs";

    // The panic below is expected — silence the hook so it does not look like
    // a real failure in the test output.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    let result = std::panic::catch_unwind(|| {
        let _logs = common::TempLogDir::new(dir);
        fs::create_dir_all(dir).expect("directory should be created");
        assert!(Path::new(dir).exists());

        panic!("the test fails before cleanup");
    });

    std::panic::set_hook(hook);

    assert!(result.is_err(), "the panic should have happened");
    assert!(
        !Path::new(dir).exists(),
        "the directory must be gone even after a panic"
    );
}

#[test]
fn test_temp_log_dir_removes_directory_on_normal_exit() {
    let dir = "test_guard_normal_logs";

    {
        let _logs = common::TempLogDir::new(dir);
        fs::create_dir_all(dir).expect("directory should be created");
        assert!(Path::new(dir).exists());
    }

    assert!(!Path::new(dir).exists(), "the directory must be gone");
}

/// A directory may survive a previous run — the guard must start from a clean
/// one rather than inherit stale files.
#[test]
fn test_temp_log_dir_clears_leftovers_from_previous_run() {
    let dir = "test_guard_leftover_logs";
    fs::create_dir_all(dir).expect("directory should be created");
    fs::write(format!("{}/old.log", dir), b"stale").expect("file should be written");

    {
        let _logs = common::TempLogDir::new(dir);
        assert!(
            !Path::new(&format!("{}/old.log", dir)).exists(),
            "leftovers from a previous run must be removed when the guard is created"
        );
    }

    assert!(!Path::new(dir).exists());
}
