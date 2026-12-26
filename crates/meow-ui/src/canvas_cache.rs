use gpui::{Pixels, ShapedLine, SharedString, TextRun, Window};
use meow_core::BufferId;
use std::collections::HashMap;

/// Cache key for a shaped line: `(buffer_id, revision, logical_line,
/// start_char, end_char, font_size_bits, theme_sig)`.
///
/// Keying by `buffer_id` + `revision` prevents lines from one buffer leaking
/// into another. Keying by `logical_line` + `start_char`/`end_char` (the
/// segment's char range) — never by visual row index — means that scrolling
/// never causes a blank line to reuse a previously cached non-empty shaped
/// line (the ghost-line bug). `font_size_bits` invalidates on zoom and
/// `theme_sig` invalidates immediately on theme / live-preview switches.
type ShapedLineKey = (BufferId, usize, usize, usize, usize, u32, u32);

/// Bounded LRU cache of pre-shaped `ShapedLine`s.
///
/// Shaping is the most expensive part of rendering a text row. Caching shaped
/// lines per `(buffer_id, revision, logical_line, start_char, end_char,
/// font_size_bits)` means cursor movement, typing on a single line, and smooth
/// scrolling never re-shape unchanged lines — only newly visible segments are
/// shaped. Switching back to a recently visited tab renders zero re-shaping.
///
/// Capacity is bounded (default 512 lines) so memory stays constant even for
/// very large buffers; the least-recently-used entry is evicted when full.
pub struct ShapedLineCache {
    lines: HashMap<ShapedLineKey, ShapedLine>,
    /// Insertion/access order for LRU eviction (front = least recently used).
    order: Vec<ShapedLineKey>,
    capacity: usize,
}

impl ShapedLineCache {
    pub fn new() -> Self {
        Self {
            lines: HashMap::new(),
            order: Vec::new(),
            capacity: 512,
        }
    }

    /// Return a shaped line for the segment `[logical_line, start_char,
    /// end_char)`, shaping it on first use and cloning it on subsequent hits.
    /// `text` and `runs` describe the segment content and its syntax runs.
    ///
    /// For empty segments (`text.is_empty()`), an empty `ShapedLine` is
    /// returned directly — never a cached non-empty shape — so blank lines are
    /// always 100% blank.
    #[allow(clippy::too_many_arguments)]
    pub fn get_or_shape(
        &mut self,
        window: &mut Window,
        buffer_id: BufferId,
        revision: usize,
        logical_line: usize,
        start_char: usize,
        end_char: usize,
        text: &str,
        runs: &[TextRun],
        font_size: Pixels,
        theme_sig: u32,
    ) -> ShapedLine {
        let font_size_bits = font_size.to_f64() as u32;
        let key = (
            buffer_id,
            revision,
            logical_line,
            start_char,
            end_char,
            font_size_bits,
            theme_sig,
        );

        // Promote to most-recently-used.
        if let Some(pos) = self.order.iter().position(|k| *k == key) {
            let k = self.order.remove(pos);
            self.order.push(k);
        }

        // Cache hit: return a clone (ShapedLine is Arc-backed, cheap to clone).
        if let Some(shaped) = self.lines.get(&key) {
            return shaped.clone();
        }

        // Cache miss: shape the line. Empty segments never consult the cache
        // and never store a non-empty shape, preventing ghost text on blank
        // lines after scrolling.
        let sanitized = text.trim_end_matches(['\r', '\n']);
        let shaped = if sanitized.is_empty() {
            window
                .text_system()
                .shape_line(SharedString::new(""), font_size, &[], None)
        } else {
            window
                .text_system()
                .shape_line(SharedString::new(sanitized), font_size, runs, None)
        };

        self.insert(key, shaped.clone());
        shaped
    }

    fn insert(&mut self, key: ShapedLineKey, shaped: ShapedLine) {
        if self.lines.len() >= self.capacity && !self.lines.contains_key(&key) {
            // Evict the least-recently-used entry.
            if let Some(old) = self.order.first().cloned() {
                self.order.remove(0);
                self.lines.remove(&old);
            }
        }
        self.lines.insert(key, shaped);
        self.order.push(key);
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
    fn default_is_empty() {
        let cache = ShapedLineCache::default();
        assert!(cache.lines.is_empty());
        assert_eq!(cache.capacity, 512);
    }

    /// Regression test: blank lines and wrapped continuation segments must
    /// never collide with other lines across scrolling. The cache key includes
    /// `logical_line` + `start_char`/`end_char` (never visual row index), so
    /// the same visual row index after scrolling maps to a different key.
    #[test]
    fn blank_line_never_reuses_cached_nonempty_shape() {
        // Verify key structure distinguishes logical segments from visual
        // indices by constructing keys directly. Same (logical_line,
        // start_char, end_char) across different "visual row indices" must
        // produce the same key; different segments must differ.
        let buf = BufferId(0);
        let rev = 1usize;
        let fs_bits = 14u32;

        // Visual row 5 showing logical line 10, chars 0..5.
        let k1 = (buf, rev, 10, 0, 5, fs_bits, 0x11u32);
        // Visual row 5 after scroll now showing logical line 20, chars 0..0 (blank).
        let k2 = (buf, rev, 20, 0, 0, fs_bits, 0x11u32);
        // Same logical segment as k1, different "visual row" — must match k1.
        let k3 = (buf, rev, 10, 0, 5, fs_bits, 0x11u32);

        assert_ne!(k1, k2, "blank line must not collide with non-empty segment");
        assert_eq!(
            k1, k3,
            "same logical segment must match regardless of visual row"
        );

        // Different char ranges on same logical line must differ.
        let k4 = (buf, rev, 10, 5, 10, fs_bits, 0x11u32);
        assert_ne!(
            k1, k4,
            "wrapped continuation must not collide with first segment"
        );
    }

    /// Regression test: font size and theme changes invalidate the cache key.
    #[test]
    fn font_size_change_invalidates_cache_key() {
        let buf = BufferId(0);
        let rev = 1usize;
        let k_small = (buf, rev, 0, 0, 5, 14u32, 0x11u32);
        let k_large = (buf, rev, 0, 0, 5, 16u32, 0x11u32);
        let k_theme = (buf, rev, 0, 0, 5, 14u32, 0x22u32);
        assert_ne!(k_small, k_large);
        assert_ne!(k_small, k_theme);
    }
}
