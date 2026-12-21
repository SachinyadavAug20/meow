//! Server-Sent Events (SSE) line parser for LLM streaming responses.
//!
//! Reads a blocking `BufRead` line-by-line and yields complete SSE events.
//! Handles the OpenAI `[DONE]` sentinel, multi-line `data:` continuation, and
//! `event:`/`id:` fields. Zero dependencies beyond std.

use std::io::BufRead;

/// A single parsed SSE event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    /// The `event:` field, if present.
    pub event: Option<String>,
    /// The `id:` field, if present.
    pub id: Option<String>,
    /// Concatenated `data:` payload(s) for this event.
    pub data: String,
}

/// Parse SSE events from a blocking line reader.
///
/// Yields one `SseEvent` per completed event (terminated by a blank line or
/// EOF). Returns `Ok(None)` at clean EOF. Skips comment lines (`:`) and
/// unknown fields. Survives malformed frames by resuming at the next blank
/// line.
pub struct SseParser<R: BufRead> {
    reader: R,
    line_buf: String,
}

impl<R: BufRead> SseParser<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            line_buf: String::new(),
        }
    }

    /// Read the next complete SSE event.
    ///
    /// Returns `Ok(None)` on clean EOF with no pending data, `Ok(Some(event))`
    /// on a complete event, or `Err` on an I/O error.
    pub fn next_event(&mut self) -> std::io::Result<Option<SseEvent>> {
        let mut event = SseEvent {
            event: None,
            id: None,
            data: String::new(),
        };
        let mut started = false;

        loop {
            self.line_buf.clear();
            let n = self.reader.read_line(&mut self.line_buf)?;
            if n == 0 {
                // EOF: flush any pending event data.
                if started || !event.data.is_empty() {
                    return Ok(Some(event));
                }
                return Ok(None);
            }
            let line = self.line_buf.trim_end_matches(['\r', '\n']);

            // Blank line terminates the event.
            if line.is_empty() {
                if started {
                    return Ok(Some(event));
                }
                // Skip leading blank lines.
                continue;
            }

            started = true;

            // Comment lines are ignored.
            if line.starts_with(':') {
                continue;
            }

            if let Some(rest) = line.strip_prefix("data:") {
                let payload = rest.strip_prefix(' ').unwrap_or(rest);
                if !event.data.is_empty() {
                    event.data.push('\n');
                }
                event.data.push_str(payload);
                continue;
            }

            if let Some(rest) = line.strip_prefix("event:") {
                event.event = Some(rest.strip_prefix(' ').unwrap_or(rest).to_string());
                continue;
            }

            if let Some(rest) = line.strip_prefix("id:") {
                event.id = Some(rest.strip_prefix(' ').unwrap_or(rest).to_string());
                continue;
            }

            // Unknown field: ignore.
        }
    }
}

/// Returns `true` if `data` is the OpenAI stream terminator `[DONE]`.
pub fn is_done(data: &str) -> bool {
    data.trim() == "[DONE]"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn parse(input: &str) -> Vec<SseEvent> {
        let mut parser = SseParser::new(Cursor::new(input));
        let mut out = Vec::new();
        while let Some(e) = parser.next_event().unwrap() {
            out.push(e);
        }
        out
    }

    #[test]
    fn openai_style_chunks_then_done() {
        let input = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\n\
                     data: {\"choices\":[{\"delta\":{\"content\":\" world\"}}]}\n\n\
                     data: [DONE]\n\n";
        let events = parse(input);
        assert_eq!(events.len(), 3);
        assert_eq!(
            events[0].data,
            "{\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}"
        );
        assert_eq!(
            events[1].data,
            "{\"choices\":[{\"delta\":{\"content\":\" world\"}}]}"
        );
        assert!(is_done(&events[2].data));
    }

    #[test]
    fn anthropic_content_block_delta() {
        let input = "event: message_delta\n\
                     data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"hi\"}}\n\n\
                     data: [DONE]\n\n";
        let events = parse(input);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event.as_deref(), Some("message_delta"));
        assert!(events[0].data.contains("content_block_delta"));
        assert!(is_done(&events[1].data));
    }

    #[test]
    fn gemini_candidates_stream() {
        let input = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"A\"}]}]}}\n\n\
                     data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"B\"}]}]}}\n\n";
        let events = parse(input);
        assert_eq!(events.len(), 2);
        assert!(events[0].data.contains("\"text\":\"A\""));
        assert!(events[1].data.contains("\"text\":\"B\""));
    }

    #[test]
    fn multiline_data_continuation_is_joined() {
        let input = "data: {\"foo\": \"bar\"\n\
                     data: \"baz\": 1}}\n\n";
        let events = parse(input);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].data, "{\"foo\": \"bar\"\n\"baz\": 1}}");
    }

    #[test]
    fn comment_lines_and_unknown_fields_are_skipped() {
        let input = ": this is a comment\n\
                     id: msg-1\n\
                     data: hello\n\
                     unknown: ignored\n\
                     data: world\n\n";
        let events = parse(input);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id.as_deref(), Some("msg-1"));
        assert_eq!(events[0].data, "hello\nworld");
    }

    #[test]
    fn empty_input_yields_no_events() {
        let events = parse("");
        assert!(events.is_empty());
    }

    #[test]
    fn trailing_data_without_blank_flushes_on_eof() {
        let events = parse("data: partial\n");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].data, "partial");
    }
}
