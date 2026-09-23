//! Shows what a log line looks like in each file format.
//!
//! ```text
//! cargo run --example formats -- text
//! cargo run --example formats -- json
//! ```
//!
//! The configuration can only be built once per process, so the format is
//! picked by the argument and the example is run twice.

use lumelog::{
    error, info, trace, warn, ConfigBuilder, FileLoggerBuilder, FileLoggerFormat, LogLevel,
};

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "text".to_string());
    let format = match arg.as_str() {
        "json" => FileLoggerFormat::JSON,
        _ => FileLoggerFormat::TEXT,
    };

    let dir = format!("/tmp/lumelog-demo-{}", arg);
    let _ = std::fs::remove_dir_all(&dir);

    let file_logger = FileLoggerBuilder::new()
        .enabled(true)
        .dir_path(dir.clone())
        .format(format);

    // In a real service this closure would read the current OpenTelemetry span;
    // here a fixed value keeps the example self-contained.
    lumelog::set_context_provider(Box::new(|| {
        vec![(
            "trace_id".to_string(),
            "4bf92f3577b34da6a3ce929d0e0e4736".to_string(),
        )]
    }))
    .expect("no provider registered yet");

    ConfigBuilder::new()
        .level(LogLevel::TRACE)
        .with_time(true)
        .console(true)
        .file_logger(file_logger)
        .build()
        .expect("logging should initialize");

    println!("=== console ===");
    // info / warn / debug carry no call site; error / trace do.
    info!("service started on port {}", 8080);
    warn!("cache hit ratio dropped to {}%", 42);
    error!("upstream {} failed: {}", "identity", "connection reset");
    trace!("payload = {:?}", vec![1, 2, 3]);
    info!("a message with \"quotes\", a backslash \\ and a newline\nsecond line");

    println!("\n=== file ({}) ===", dir);
    let day = std::process::Command::new("date")
        .args(["-u", "+%Y-%m-%d"])
        .output()
        .expect("date should run");
    let day = String::from_utf8_lossy(&day.stdout).trim().to_string();

    let path = format!("{}/{}.log", dir, day);
    match std::fs::read_to_string(&path) {
        Ok(content) => print!("{}", content),
        Err(err) => println!("could not read {}: {}", path, err),
    }
}
