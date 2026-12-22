//! Accumulation of OpenAI SSE `choices[0].delta.tool_calls` fragments.
//!
//! OpenAI-compatible streams may split a single tool call across multiple SSE
//! chunks (e.g. `id` in chunk 1, `function.name` in chunk 2,
//! `function.arguments` split across chunks 3-5). This module reassembles them
//! per `index` and flushes complete [`ToolCall`]s when the stream finishes,
//! so native function calling is reliable without prompt-format drift.

use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::mpsc::Sender;

use crate::error::LunaError;
use crate::provider::send_chunk;
use crate::types::{CancelToken, StreamChunk, ToolCall};

/// One in-progress tool call, reassembled per stream index.
#[derive(Debug, Clone, Default)]
struct PartialToolCall {
    id: String,
    name: String,
    arguments: String,
}

/// Reassembles `choices[0].delta.tool_calls` fragments across SSE chunks.
///
/// Feed each chunk's `delta.tool_calls` array with [`feed`](Self::feed), then
/// call [`flush`](Self::flush) when `finish_reason == "tool_calls"` or at
/// `[DONE]` to emit the completed [`ToolCall`]s.
#[derive(Debug, Default)]
pub(crate) struct ToolCallAccumulator {
    parts: BTreeMap<usize, PartialToolCall>,
}

impl ToolCallAccumulator {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Accumulate `id`, `function.name`, and `function.arguments` for each
    /// tool-call fragment indexed by `tc["index"]`. Arguments are concatenated
    /// across chunks so split JSON is reassembled. Nothing is emitted yet.
    pub(crate) fn feed(&mut self, tool_calls: &[Value]) {
        for tc in tool_calls {
            let index = tc.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let partial = self.parts.entry(index).or_default();
            if let Some(id) = tc.get("id").and_then(|v| v.as_str())
                && !id.is_empty()
            {
                partial.id = id.to_string();
            }
            if let Some(function) = tc.get("function") {
                if let Some(name) = function.get("name").and_then(|v| v.as_str())
                    && !name.is_empty()
                {
                    partial.name = name.to_string();
                }
                if let Some(args) = function.get("arguments").and_then(|v| v.as_str()) {
                    partial.arguments.push_str(args);
                }
            }
        }
    }

    /// Flush all accumulated non-empty tool calls as
    /// `StreamChunk::ToolCallDelta`s, then clear the accumulator.
    pub(crate) fn flush(
        &mut self,
        tx: &Sender<StreamChunk>,
        cancel: &CancelToken,
    ) -> Result<(), LunaError> {
        for partial in self.parts.values() {
            if partial.id.is_empty() && partial.name.is_empty() && partial.arguments.is_empty() {
                continue;
            }
            send_chunk(
                tx,
                StreamChunk::ToolCallDelta(ToolCall {
                    id: partial.id.clone(),
                    name: partial.name.clone(),
                    arguments: partial.arguments.clone(),
                }),
                cancel,
            )?;
        }
        self.parts.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CancelToken;
    use serde_json::{Map, Value};
    use std::sync::mpsc::channel;

    /// Build a `delta.tool_calls` entry: `{"index", "id", "function": {"name", "arguments"}}`.
    /// `arguments` is stored verbatim as the argument string so we can test
    /// concatenation of split JSON across chunks.
    fn tool_call(index: usize, id: &str, name: &str, arguments: &str) -> Value {
        let mut function = Map::new();
        function.insert("name".into(), Value::String(name.into()));
        function.insert("arguments".into(), Value::String(arguments.into()));
        let mut m = Map::new();
        m.insert("index".into(), Value::from(index));
        m.insert("id".into(), Value::String(id.into()));
        m.insert("function".into(), Value::Object(function));
        Value::Object(m)
    }

    #[test]
    fn accumulates_split_arguments_across_chunks() {
        let mut acc = ToolCallAccumulator::new();
        acc.feed(&[tool_call(0, "call_1", "read_file", "")]);
        acc.feed(&[tool_call(0, "", "", "{\"path\": \"src/")]);
        acc.feed(&[tool_call(0, "", "", "main.rs\"}")]);

        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.flush(&tx, &cancel).unwrap();

        let got: Vec<StreamChunk> = rx.try_iter().collect();
        assert_eq!(got.len(), 1);
        let StreamChunk::ToolCallDelta(call) = &got[0] else {
            panic!("expected ToolCallDelta")
        };
        assert_eq!(call.id, "call_1");
        assert_eq!(call.name, "read_file");
        assert_eq!(call.arguments, r#"{"path": "src/main.rs"}"#);
    }

    #[test]
    fn handles_two_parallel_tool_calls() {
        let mut acc = ToolCallAccumulator::new();
        acc.feed(&[
            tool_call(0, "call_a", "read_file", ""),
            tool_call(1, "call_b", "list_dir", ""),
        ]);
        acc.feed(&[
            tool_call(0, "", "", "{\"path\": \"a.txt\"}"),
            tool_call(1, "", "", "{\"path\": \".\"}"),
        ]);

        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.flush(&tx, &cancel).unwrap();

        let got: Vec<StreamChunk> = rx.try_iter().collect();
        assert_eq!(got.len(), 2);
        let names: Vec<&str> = got
            .iter()
            .filter_map(|c| match c {
                StreamChunk::ToolCallDelta(call) => Some(call.name.as_str()),
                _ => None,
            })
            .collect();
        assert!(names.contains(&"read_file"));
        assert!(names.contains(&"list_dir"));
    }

    #[test]
    fn flush_skips_empty_tool_calls() {
        let mut acc = ToolCallAccumulator::new();
        acc.feed(&[tool_call(5, "", "", "")]);
        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.flush(&tx, &cancel).unwrap();
        let got: Vec<StreamChunk> = rx.try_iter().collect();
        assert!(got.is_empty());
    }

    #[test]
    fn flush_clears_accumulator() {
        let mut acc = ToolCallAccumulator::new();
        acc.feed(&[tool_call(0, "c1", "read_file", "{}")]);
        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.flush(&tx, &cancel).unwrap();
        let first: Vec<StreamChunk> = rx.try_iter().collect();
        assert_eq!(first.len(), 1);
        let (tx2, rx2) = channel::<StreamChunk>();
        acc.flush(&tx2, &cancel).unwrap();
        let second: Vec<StreamChunk> = rx2.try_iter().collect();
        assert!(second.is_empty());
    }
}
