//! A record that will be dropped must not cost a formatted string.
//!
//! Its own test binary: `CONFIG` can only be set once per process, and this
//! test needs a log level of its own.

use std::sync::atomic::{AtomicBool, Ordering};

use lumelog::{debug, error, info, ConfigBuilder, LogLevel};

static FORMATTED: AtomicBool = AtomicBool::new(false);

/// Reports whether anybody asked it to render itself.
struct Tattletale;

impl std::fmt::Debug for Tattletale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        FORMATTED.store(true, Ordering::SeqCst);
        write!(f, "rendered")
    }
}

#[test]
fn test_arguments_are_not_formatted_for_a_dropped_record() {
    ConfigBuilder::new()
        .level(LogLevel::ERROR)
        .console(false)
        .build()
        .expect("logging should initialize");

    // DEBUG is below the configured ERROR, so this record is dropped.
    debug!("payload = {:?}", Tattletale);
    assert!(
        !FORMATTED.swap(false, Ordering::SeqCst),
        "a dropped record must not format its arguments"
    );

    // INFO is dropped as well.
    info!("payload = {:?}", Tattletale);
    assert!(
        !FORMATTED.swap(false, Ordering::SeqCst),
        "a dropped record must not format its arguments"
    );

    // ERROR passes the level check, so the argument must be rendered.
    error!("payload = {:?}", Tattletale);
    assert!(
        FORMATTED.swap(false, Ordering::SeqCst),
        "a record that is kept must format its arguments"
    );
}
