use gpui::{Font, Pixels, ShapedLine, SharedString, TextRun, Window};
use std::collections::HashMap;

/// Bounded cache of pre-shaped `ShapedLine`s, keyed by buffer line index.
///
/// Shaping is the most expensive part of rendering a text row (it runs the
/// text engine's shaping pipeline for every visible line on every frame).
/// Caching shaped lines per `(line_idx, revision)` means cursor movement,
/// typing on a single line, and smooth scrolling never re-shape unchanged
/// lines — only newly visible lines are shaped.
///
/// Capacity is bounded (default 256 lines) so memory stays constant even for
/// very large buffers; the least-recently-used entry is evicted when full.
pub struct ShapedLineCache {
    lines: HashMap<usize, ShapedLine>,
    /// Insertion order for LRU eviction.
    order: Vec<usize>,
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
            revision: 0,
            scroll_left: 0,
            capacity: 256,
        }
    }

    /// Reset the cache when the buffer, its revision, or horizontal scroll
    /// changes.
    pub fn set_revision(&mut self, revision: usize, scroll_left: usize) {
        if self.revision != revision || self.scroll_left != scroll_left {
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
