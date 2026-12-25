//! Accumulation of Anthropic SSE `content_block_start` →
//! `content_block_delta` (`input_json_delta`) → `content_block_stop`
//! `tool_use` fragments.
//!
//! Anthropic streams a single `tool_use` content block across multiple SSE
//! events: `content_block_start` carries `id` + `name`, one or more
//! `content_block_delta` events carry `input_json_delta.partial_json`
//! fragments, and `content_block_stop` marks the block complete. This module
//! reassembles them per content-block index and flushes complete
//! [`ToolCall`]s as [`StreamChunk::ToolCallDelta`]s.

use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::mpsc::Sender;

use crate::error::LunaError;
use crate::provider::send_chunk;
use crate::types::{CancelToken, StreamChunk, ToolCall};

/// One in-progress `tool_use` content block, reassembled per block index.
#[derive(Debug, Clone, Default)]
struct PartialToolCall {
    id: String,
    name: String,
    arguments: String,
}

/// Reassembles Anthropic `tool_use` content blocks across SSE events.
///
/// Feed each event with [`content_block_start`](Self::content_block_start),
/// [`content_block_delta`](Self::content_block_delta), and
/// [`content_block_stop`](Self::content_block_stop), then flush completed
/// non-empty blocks as [`ToolCall`]s.
#[derive(Debug, Default)]
pub(crate) struct AnthropicToolAccumulator {
    blocks: BTreeMap<usize, PartialToolCall>,
}

impl AnthropicToolAccumulator {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Handle a `content_block_start` event: if the content block is a
    /// `tool_use`, record its `id` and `name` for the given block index.
    pub(crate) fn content_block_start(&mut self, index: usize, content_block: &Value) {
        let rtype = content_block.get("type").and_then(|v| v.as_str());
        if rtype != Some("tool_use") {
            return;
        }
        let id = content_block
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let name = content_block
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let entry = self.blocks.entry(index).or_default();
        entry.id = id;
        entry.name = name;
    }

    /// Handle a `content_block_delta` event: append `partial_json` from an
    /// `input_json_delta` to the active block's arguments. Only blocks that
    /// were started via `content_block_start` are touched, so a stray delta
    /// never creates an empty-name phantom tool call.
    pub(crate) fn content_block_delta(&mut self, index: usize, delta: &Value) {
        let dtype = delta.get("type").and_then(|v| v.as_str());
        if dtype != Some("input_json_delta") {
            return;
        }
        // Never create a block here: only append to blocks that already have a
        // `content_block_start`. This prevents phantom tool calls with empty
        // names/arguments.
        if !self.blocks.contains_key(&index) {
            return;
        }
        let partial = delta
            .get("partial_json")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        self.blocks
            .get_mut(&index)
            .expect("contains_key just returned true")
            .arguments
            .push_str(partial);
    }

    /// Handle a `content_block_stop` event: flush the completed block for the
    /// given index as a [`StreamChunk::ToolCallDelta`] (if non-empty), then
    /// drop it from the accumulator.
    pub(crate) fn content_block_stop(
        &mut self,
        index: usize,
        tx: &Sender<StreamChunk>,
        cancel: &CancelToken,
    ) -> Result<(), LunaError> {
        if let Some(p) = self.blocks.remove(&index) {
            if p.id.is_empty() && p.name.is_empty() && p.arguments.is_empty() {
                return Ok(());
            }
            send_chunk(
                tx,
                StreamChunk::ToolCallDelta(ToolCall {
                    id: p.id,
                    name: p.name,
                    arguments: p.arguments,
                }),
                cancel,
            )?;
        }
        Ok(())
    }

    /// Flush any in-flight (started but not stopped) tool_use blocks on EOF so
    /// no partial tool call is silently dropped.
    pub(crate) fn flush_remaining(
        &mut self,
        tx: &Sender<StreamChunk>,
        cancel: &CancelToken,
    ) -> Result<(), LunaError> {
        let indices: Vec<usize> = self.blocks.keys().copied().collect();
        for index in indices {
            self.content_block_stop(index, tx, cancel)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CancelToken;
    use serde_json::{Map, Value};
    use std::sync::mpsc::channel;

    fn tool_use(id: &str, name: &str) -> Value {
        let mut m = Map::new();
        m.insert("type".into(), Value::String("tool_use".into()));
        m.insert("id".into(), Value::String(id.into()));
        m.insert("name".into(), Value::String(name.into()));
        Value::Object(m)
    }

    fn delta_json(partial: &str) -> Value {
        let mut d = Map::new();
        d.insert("type".into(), Value::String("input_json_delta".into()));
        d.insert("partial_json".into(), Value::String(partial.into()));
        Value::Object(d)
    }

    #[test]
    fn assembles_split_input_json_delta_across_events() {
        let mut acc = AnthropicToolAccumulator::new();
        acc.content_block_start(0, &tool_use("call_1", "read_file"));
        acc.content_block_delta(0, &delta_json("{\"path\": \"src/"));
        acc.content_block_delta(0, &delta_json("main.rs\"}"));

        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.content_block_stop(0, &tx, &cancel).unwrap();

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
    fn ignores_text_content_blocks() {
        let mut acc = AnthropicToolAccumulator::new();
        let mut text = Map::new();
        text.insert("type".into(), Value::String("text".into()));
        text.insert("text".into(), Value::String("hello".into()));
        acc.content_block_start(0, &Value::Object(text));

        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.content_block_stop(0, &tx, &cancel).unwrap();
        let got: Vec<StreamChunk> = rx.try_iter().collect();
        assert!(got.is_empty());
    }

    #[test]
    fn stop_without_start_emits_nothing() {
        let mut acc = AnthropicToolAccumulator::new();
        let (tx, rx) = channel::<StreamChunk>();
        let cancel = CancelToken::new();
        acc.content_block_stop(3, &tx, &cancel).unwrap();
        let got: Vec<StreamChunk> = rx.try_iter().collect();
        assert!(got.is_empty());
    }
}
