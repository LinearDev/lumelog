//! Turning a log record into the two strings the crate emits: a styled line for
//! the console and a plain one for the file.
//!
//! The shape is chosen once, by `FileLoggerFormat`, and each implementation owns
//! its own rendering. The dispatcher below is the only place that knows both
//! exist, so adding a format means adding a file — not another branch inside a
//! growing function.

use crate::{Config, FileLoggerFormat, LogLevel};

mod json;
mod text;

use json::JsonFormatter;
use text::TextFormatter;

/// Everything a formatter needs to know about a single record.
pub(crate) struct FormatInput<'a> {
    pub level: LogLevel,
    pub message: &'a str,
    pub file: Option<&'a str>,
    pub line: Option<u32>,
    pub module_path: Option<&'a str>,
    pub with_time: bool,
    /// Pairs from the registered context provider, empty when there is none.
    pub context: &'a [(String, String)],
}

pub(crate) trait LineFormatter {
    /// Returns the pair `(styled console line, plain file line)`.
    fn format(&self, input: &FormatInput) -> (String, String);
}

/// Renders a record with the formatter the configuration asks for.
pub(crate) fn formatter(
    config_ref: &Config,
    level: LogLevel,
    message: &str,
    file: Option<&str>,
    line: Option<u32>,
    module_path: Option<&str>,
    fields: Vec<(String, String)>,
) -> (String, String) {
    // Fields written at the call site win over the global provider: the record
    // knows more about itself than a process-wide closure does.
    let mut context = fields;

    for (key, value) in crate::context::context_pairs() {
        if !context.iter().any(|(existing, _)| existing == &key) {
            context.push((key, value));
        }
    }

    let input = FormatInput {
        level,
        message,
        file,
        line,
        module_path,
        with_time: config_ref.log_with_time,
        context: &context,
    };

    match config_ref.file_logger_config.log_format {
        FileLoggerFormat::TEXT => TextFormatter.format(&input),
        FileLoggerFormat::JSON => JsonFormatter.format(&input),
    }
}
