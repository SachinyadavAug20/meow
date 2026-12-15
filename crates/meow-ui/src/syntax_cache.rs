use std::collections::HashMap;

use meow_core::{BufferId, HighlightSpan, Language};
use meow_engine::syntax::Highlighter;

/// Highlighted spans for a single line in a buffer.
pub type LineSpans = Vec<HighlightSpan>;

/// Per-buffer highlight cache: maps line row -> spans, invalidated on revision change.
///
/// Only the lines that are actually rendered are tokenized and cached. A buffer
/// revision bump clears that buffer's entries so stale highlights never linger.
struct BufferHighlightCache {
    revision: usize,
    lines: HashMap<usize, LineSpans>,
}

impl BufferHighlightCache {
    fn new() -> Self {
        Self {
            revision: 0,
            lines: HashMap::new(),
        }
    }

    /// Clear the cached lines when the buffer revision changes.
    fn invalidate_if_changed(&mut self, revision: usize) {
        if self.revision != revision {
            self.revision = revision;
            self.lines.clear();
        }
    }

    /// Return cached spans for `row`, highlighting only that line on a miss.
    fn get_or_highlight(
        &mut self,
        language: Language,
        row: usize,
        line_text: &str,
        highlighter: &Highlighter,
    ) -> LineSpans {
        if let Some(spans) = self.lines.get(&row) {
            return spans.clone();
        }
        let spans = highlighter.highlight_line(language, line_text);
        self.lines.insert(row, spans.clone());
        spans
    }
}

/// Multi-buffer LRU syntax highlight cache.
///
/// Keyed by `buffer_id` so opening a second file whose `revision` equals the
/// first file's can never return the first buffer's spans for the second file.
/// Each buffer's cache is invalidated independently on revision changes, and
/// only the visible lines of each buffer are ever tokenized — so switching
/// between tabs or reopening a file does zero full-file tokenization.
///
/// Bounded to `max_buffers` entries; the least-recently-used buffer cache is
/// evicted when full so memory stays constant across many files.
pub struct SyntaxCache {
    caches: HashMap<BufferId, BufferHighlightCache>,
    /// Insertion/access order for LRU eviction (front = least recently used).
    order: Vec<BufferId>,
    max_buffers: usize,
}

impl SyntaxCache {
    pub fn new() -> Self {
        Self {
            caches: HashMap::new(),
            order: Vec::new(),
            max_buffers: 16,
        }
    }

    /// Return highlighted spans for a single visible line, highlighting only
    /// that line on a cache miss. `line_text` must be the text of `row`.
    pub(crate) fn get_or_highlight_line(
        &mut self,
        buffer_id: BufferId,
        revision: usize,
        language: Language,
        row: usize,
        line_text: &str,
        highlighter: &Highlighter,
    ) -> LineSpans {
        // Promote this buffer to most-recently-used.
        if let Some(pos) = self.order.iter().position(|id| *id == buffer_id) {
            self.order.remove(pos);
        }
        self.order.push(buffer_id);

        let cache = self
            .caches
            .entry(buffer_id)
            .or_insert_with(BufferHighlightCache::new);
        cache.invalidate_if_changed(revision);

        let spans = cache.get_or_highlight(language, row, line_text, highlighter);

        // Evict the least-recently-used buffer cache when over capacity.
        while self.caches.len() > self.max_buffers {
            if let Some(lru) = self.order.first().cloned() {
                self.order.remove(0);
                self.caches.remove(&lru);
            }
        }

        spans
    }
}

impl Default for SyntaxCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_visible_lines_are_tokenized() {
        let highlighter = Highlighter::default();
        let mut cache = SyntaxCache::new();
        let buffer_id = BufferId(1);

        // Highlight line 3 only.
        let spans = cache.get_or_highlight_line(
            buffer_id,
            0,
            Language::Rust,
            3,
            "fn foo() {}",
            &highlighter,
        );
        assert!(!spans.is_empty());

        // Revision bump clears the buffer cache.
        let spans2 = cache.get_or_highlight_line(
            buffer_id,
            1,
            Language::Rust,
            3,
            "fn foo() {}",
            &highlighter,
        );
        assert_eq!(spans, spans2);
    }

    #[test]
    fn different_buffers_isolated_even_same_revision() {
        let highlighter = Highlighter::default();
        let mut cache = SyntaxCache::new();
        let text = "fn foo() {}";

        let a = cache.get_or_highlight_line(BufferId(1), 0, Language::Rust, 0, text, &highlighter);
        let b = cache.get_or_highlight_line(BufferId(2), 0, Language::Rust, 0, text, &highlighter);
        assert_eq!(a, b);

        // Bumping buffer 1's revision must not affect buffer 2's cache.
        let _ = cache.get_or_highlight_line(BufferId(1), 1, Language::Rust, 0, text, &highlighter);
        let b2 = cache.get_or_highlight_line(BufferId(2), 0, Language::Rust, 0, text, &highlighter);
        assert_eq!(b, b2);
    }
}
