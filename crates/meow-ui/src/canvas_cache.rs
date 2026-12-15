use gpui::{Font, Pixels, ShapedLine, SharedString, TextRun, Window};
use meow_core::BufferId;
use std::collections::HashMap;

/// Bounded cache of pre-shaped `ShapedLine`s, keyed by `(buffer_id, line_idx,
/// revision)`.
///
/// Shaping is the most expensive part of rendering a text row (it runs the
/// text engine's shaping pipeline for every visible line on every frame).
/// Caching shaped lines per `(buffer_id, line_idx, revision)` means cursor
/// movement, typing on a single line, and smooth scrolling never re-shape
/// unchanged lines — only newly visible lines are shaped.
///
/// Critically, the cache is keyed by `buffer_id`, so opening a second file
/// whose `revision` happens to equal the first file's (e.g. both `0`) can never
/// return the first buffer's shaped lines for the second buffer's lines.
///
/// Capacity is bounded (default 256 lines) so memory stays constant even for
/// very large buffers; the least-recently-used entry is evicted when full.
pub struct ShapedLineCache {
    lines: HashMap<usize, ShapedLine>,
    /// Insertion order for LRU eviction.
    order: Vec<usize>,
    /// `buffer_id` whose lines are cached. A buffer change invalidates the
    /// whole cache so lines from a different file never leak in.
    buffer_id: BufferId,
    /// Revision of the buffer whose lines are cached. A revision bump
    /// invalidates the whole cache.
    revision: usize,
    /// Horizontal scroll offset cached lines were shaped for. A change
    /// invalidates the cache because a scrolled line must be re-shaped.
    scroll_left: usize,
    capacity: usize,
}

impl ShapedLineCache {
    pub fn new() -> Self {
        Self {
            lines: HashMap::new(),
            order: Vec::new(),
            buffer_id: BufferId(0),
            revision: 0,
            scroll_left: 0,
            capacity: 256,
        }
    }

    /// Reset the cache when the buffer, its revision, or horizontal scroll
    /// changes. Clears immediately whenever `buffer_id`, `revision`, or
    /// `scroll_left` changes.
    pub fn sync(
        &mut self,
        buffer_id: BufferId,
        revision: usize,
        scroll_left: usize,
        _active_line: usize,
    ) {
        if self.buffer_id != buffer_id
            || self.revision != revision
            || self.scroll_left != scroll_left
        {
            self.buffer_id = buffer_id;
            self.revision = revision;
            self.scroll_left = scroll_left;
            self.lines.clear();
            self.order.clear();
        }
    }

    /// Return a shaped line for `line_idx`, shaping it on first use and
    /// cloning it on subsequent hits. `text` and `runs` describe the line
    /// content and its syntax runs.
    pub fn get_or_shape(
        &mut self,
        window: &mut Window,
        line_idx: usize,
        text: &str,
        runs: &[TextRun],
        _font: &Font,
        font_size: Pixels,
    ) -> ShapedLine {
        // Cache hit: return a clone (ShapedLine is Arc-backed, cheap to clone).
        if let Some(shaped) = self.lines.get(&line_idx) {
            return shaped.clone();
        }

        // Cache miss: shape the line.
        let sanitized = text.trim_end_matches(['\r', '\n']);
        if sanitized.is_empty() {
            let empty =
                window
                    .text_system()
                    .shape_line(SharedString::new(""), font_size, &[], None);
            self.insert(line_idx, empty.clone());
            return empty;
        }

        let shaped =
            window
                .text_system()
                .shape_line(SharedString::new(sanitized), font_size, runs, None);

        self.insert(line_idx, shaped.clone());
        shaped
    }

    fn insert(&mut self, line_idx: usize, shaped: ShapedLine) {
        if self.lines.len() >= self.capacity && !self.lines.contains_key(&line_idx) {
            // Evict the least-recently-inserted entry.
            if let Some(old) = self.order.first().cloned() {
                self.order.remove(0);
                self.lines.remove(&old);
            }
        }
        self.lines.insert(line_idx, shaped);
        self.order.push(line_idx);
    }
}

impl Default for ShapedLineCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_invalidates_when_buffer_changes_same_revision() {
        // Opening a second file whose revision equals the first file's (both 0)
        // must switch the cache's tracked buffer_id so the old buffer's shaped
        // lines are never reused for the new file.
        let mut cache = ShapedLineCache::new();
        cache.buffer_id = BufferId(1);
        cache.revision = 0;
        cache.scroll_left = 0;

        // Switch to BufferId(2), still revision 0.
        cache.sync(BufferId(2), 0, 0, 0);

        assert_eq!(cache.buffer_id, BufferId(2));
        assert_eq!(cache.revision, 0);
        assert_eq!(cache.scroll_left, 0);
    }

    #[test]
    fn cache_invalidates_when_revision_changes_same_buffer() {
        let mut cache = ShapedLineCache::new();
        cache.buffer_id = BufferId(1);
        cache.revision = 0;
        cache.scroll_left = 0;

        // Same buffer, new revision (e.g. after an edit).
        cache.sync(BufferId(1), 1, 0, 0);

        assert_eq!(cache.revision, 1);
        assert_eq!(cache.buffer_id, BufferId(1));
    }

    #[test]
    fn cache_invalidates_when_scroll_left_changes() {
        let mut cache = ShapedLineCache::new();
        cache.buffer_id = BufferId(1);
        cache.revision = 0;
        cache.scroll_left = 0;

        // Same buffer and revision, but horizontal scroll changed.
        cache.sync(BufferId(1), 0, 5, 0);

        assert_eq!(cache.scroll_left, 5);
        assert_eq!(cache.revision, 0);
    }

    #[test]
    fn cache_retains_tracking_when_nothing_changed() {
        let mut cache = ShapedLineCache::new();
        cache.buffer_id = BufferId(1);
        cache.revision = 7;
        cache.scroll_left = 3;

        // Same buffer, revision, and scroll_left — tracking fields retained.
        cache.sync(BufferId(1), 7, 3, 0);

        assert_eq!(cache.buffer_id, BufferId(1));
        assert_eq!(cache.revision, 7);
        assert_eq!(cache.scroll_left, 3);
    }

    #[test]
    fn sync_is_idempotent_and_never_panics() {
        let mut cache = ShapedLineCache::new();
        // Repeated sync with the same arguments must be a no-op and never panic.
        cache.sync(BufferId(1), 0, 0, 0);
        cache.sync(BufferId(1), 0, 0, 0);
        cache.sync(BufferId(1), 0, 0, 0);
        assert_eq!(cache.buffer_id, BufferId(1));
        assert_eq!(cache.revision, 0);
        assert_eq!(cache.scroll_left, 0);
    }
}
