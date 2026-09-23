//! Machine-readable output: one JSON object per line, for log shippers.
//!
//! Escaping is written by hand rather than pulled from `serde_json`: the crate
//! keeps its dependency list short, and the rules of RFC 8259 for a string are
//! small enough to state in one `match` — provided they are also tested, which
//! they are at the bottom of this file.

use chrono::SecondsFormat;

use super::text::TextFormatter;
use super::{FormatInput, LineFormatter};

/// Field names the formatter writes itself; a provider cannot overwrite them.
const RESERVED_KEYS: [&str; 6] = ["time", "level", "message", "file", "line", "module"];

pub(crate) struct JsonFormatter;

impl LineFormatter for JsonFormatter {
    fn format(&self, input: &FormatInput) -> (String, String) {
        // The console is read by a person, so the styled half stays text; only
        // the file gets the object. JSON in a terminal is a wall of quotes.
        let (styled, _) = TextFormatter.format(input);

        let mut json = String::with_capacity(96 + input.message.len());
        json.push('{');

        if input.with_time {
            json.push_str("\"time\":\"");
            json.push_str(&chrono::Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true));
            json.push_str("\",");
        }

        // Level names come from the enum, so they need no escaping.
        json.push_str("\"level\":\"");
        json.push_str(&format!("{:?}", input.level));
        json.push_str("\",\"message\":\"");
        json.push_str(&escape_json(input.message));
        json.push('"');

        // The call site is attached by `error!` and `trace!`. The previous JSON
        // branch dropped it, so switching formats quietly cost you the origin
        // of every error.
        if let (Some(file), Some(line), Some(module)) = (input.file, input.line, input.module_path)
        {
            json.push_str(",\"file\":\"");
            json.push_str(&escape_json(file));
            json.push_str("\",\"line\":");
            json.push_str(&line.to_string());
            json.push_str(",\"module\":\"");
            json.push_str(&escape_json(module));
            json.push('"');
        }

        // Context pairs sit next to `level`, which is where a log shipper
        // looks for them. Keys that would collide with a field written above
        // are skipped: a duplicate key makes the object ambiguous, and the
        // record's own data has to win over whatever a provider returns.
        for (key, value) in input.context {
            if RESERVED_KEYS.contains(&key.as_str()) {
                continue;
            }

            json.push_str(",\"");
            json.push_str(&escape_json(key));
            json.push_str("\":\"");
            json.push_str(&escape_json(value));
            json.push('"');
        }

        json.push('}');

        (styled, json)
    }
}

/// Escapes a string for use inside JSON quotes, per RFC 8259 section 7.
///
/// Only the quote, the backslash and the control characters below `0x20` have
/// to be escaped; everything else — including any non-ASCII text — is already
/// valid inside a UTF-8 JSON document and passes through untouched.
pub(crate) fn escape_json(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());

    for c in raw.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            // Any remaining control character has no short form and must be
            // written as a \u escape, or the line is not valid JSON.
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::escape_json;

    #[test]
    fn leaves_ordinary_text_alone() {
        assert_eq!(escape_json("service started on port 8080"), "service started on port 8080");
        assert_eq!(escape_json(""), "");
    }

    #[test]
    fn escapes_the_two_characters_that_would_break_the_string() {
        assert_eq!(escape_json(r#"say "hi""#), r#"say \"hi\""#);
        assert_eq!(escape_json(r"C:\logs"), r"C:\\logs");
    }

    #[test]
    fn escapes_whitespace_control_characters_with_their_short_forms() {
        assert_eq!(escape_json("a\nb"), "a\\nb");
        assert_eq!(escape_json("a\rb"), "a\\rb");
        assert_eq!(escape_json("a\tb"), "a\\tb");
        assert_eq!(escape_json("a\u{08}b"), "a\\bb");
        assert_eq!(escape_json("a\u{0c}b"), "a\\fb");
    }

    /// A multi-line message must stay one line: a log shipper reads a line as
    /// a record, and a raw newline would split it in two.
    #[test]
    fn keeps_a_multiline_message_on_one_line() {
        let escaped = escape_json("first\nsecond");

        assert!(!escaped.contains('\n'));
        assert_eq!(escaped, "first\\nsecond");
    }

    #[test]
    fn writes_remaining_control_characters_as_unicode_escapes() {
        assert_eq!(escape_json("\u{01}"), "\\u0001");
        assert_eq!(escape_json("\u{1f}"), "\\u001f");
        assert_eq!(escape_json("bell\u{07}"), "bell\\u0007");
    }

    /// Non-ASCII text is valid inside a UTF-8 JSON string as it is; escaping it
    /// would only make the file harder to read.
    #[test]
    fn passes_non_ascii_through() {
        assert_eq!(escape_json("привет"), "привет");
        assert_eq!(escape_json("日本語"), "日本語");
        assert_eq!(escape_json("emoji 🎬"), "emoji 🎬");
    }

    #[test]
    fn handles_everything_at_once() {
        assert_eq!(
            escape_json("path \"C:\\log\"\nline\ttwo\u{02}"),
            "path \\\"C:\\\\log\\\"\\nline\\ttwo\\u0002"
        );
    }
}
