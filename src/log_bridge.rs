//! Capturing records written through the `log` facade.
//!
//! Most of the ecosystem — actix, reqwest, hyper, database drivers — logs
//! through the `log` crate. Without a logger installed those records go
//! nowhere, so a service sees its own lines and nothing from its dependencies.
//! This bridge hands them to lumelog, file, format and context included.
//!
//! Behind the `log` feature, which is off by default: a crate that does not ask
//! for the bridge should not pay for the dependency.

use log::{Level, Metadata, Record};

use crate::LogLevel;

struct Bridge;

/// `log`'s levels map one to one onto ours.
fn level_of(level: Level) -> LogLevel {
    match level {
        Level::Error => LogLevel::ERROR,
        Level::Warn => LogLevel::WARN,
        Level::Info => LogLevel::INFO,
        Level::Debug => LogLevel::DEBUG,
        Level::Trace => LogLevel::TRACE,
    }
}

impl log::Log for Bridge {
    fn enabled(&self, metadata: &Metadata) -> bool {
        crate::__private_log::enabled(&level_of(metadata.level()))
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        // `log` carries the call site of the crate that emitted the record, so
        // a warning from a dependency still points at its own source.
        crate::__private_log::log_with_fields(
            level_of(record.level()),
            &record.args().to_string(),
            record.file(),
            record.line(),
            record.module_path(),
            Vec::new(),
        );
    }

    fn flush(&self) {}
}

static BRIDGE: Bridge = Bridge;

/// Routes everything written through the `log` facade into lumelog.
///
/// Call it once, after the configuration is built. Returns `Err` if another
/// logger is already installed — `log` allows only one per process.
///
/// # Examples
/// ```rust,no_run
/// use lumelog::ConfigBuilder;
///
/// ConfigBuilder::new().build().expect("Failed to initialize logging");
/// lumelog::capture_log_crate().expect("no other logger installed");
///
/// // A record from any dependency now lands in the same file.
/// log::warn!("connection pool is saturated");
/// ```
pub fn capture_log_crate() -> Result<(), String> {
    log::set_logger(&BRIDGE).map_err(|e| e.to_string())?;

    // The real decision is made by our own level check; this only stops `log`
    // from filtering records before we ever see them.
    log::set_max_level(log::LevelFilter::Trace);

    Ok(())
}
