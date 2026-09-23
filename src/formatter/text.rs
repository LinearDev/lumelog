//! Human-readable output: `2026-09-23 10:15:02 INFO src/main.rs:42 [app] message`.

use colored::Colorize;

use super::{FormatInput, LineFormatter};
use crate::style::{style_level, style_time};

pub(crate) struct TextFormatter;

impl LineFormatter for TextFormatter {
    fn format(&self, input: &FormatInput) -> (String, String) {
        let mut plain = Vec::<String>::with_capacity(4);
        let mut styled = Vec::<String>::with_capacity(4);

        if input.with_time {
            // One call for both lines: asking twice could put two different
            // timestamps on the same record.
            let (styled_time, plain_time) = style_time();
            styled.push(styled_time);
            plain.push(plain_time);
        }

        styled.push(style_level(input.level.clone()));
        plain.push(format!("{:?}", input.level));

        if let (Some(f), Some(l), Some(m)) = (input.file, input.line, input.module_path) {
            let origin = format!("{}:{} [{}]", f, l, m);
            styled.push(origin.clone().bright_black().to_string());
            plain.push(origin);
        }

        styled.push(input.message.to_string());
        plain.push(input.message.to_string());

        // Context goes at the end, logfmt style, so the message stays where the
        // eye looks for it.
        for (key, value) in input.context {
            let pair = format!("{}={}", key, value);
            styled.push(pair.clone().bright_black().to_string());
            plain.push(pair);
        }

        (styled.join(" "), plain.join(" "))
    }
}
