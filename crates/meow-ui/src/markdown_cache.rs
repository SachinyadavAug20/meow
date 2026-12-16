//! Bounded cache of parsed `MarkdownDoc`s, keyed by `(buffer_id, revision)`.
//!
//! Markdown parsing is expensive (full-document AST walk). Caching by
//! `(buffer_id, revision)` means cursor movement, scrolling, and theme changes
//! never re-parse the document — only edits (revision bump) invalidate.

use meow_core::{BufferId, MarkdownDoc};
use std::collections::HashMap;

pub struct MarkdownCache {
    entries: HashMap<(BufferId, usize), MarkdownDoc>,
    /// Insertion order for LRU eviction (front = least recently used).
    order: Vec<(BufferId, usize)>,
    capacity: usize,
}

impl MarkdownCache {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            order: Vec::new(),
            capacity: 32,
        }
    }

    /// Returns the cached `MarkdownDoc` if `(buffer_id, revision)` still
    /// matches, otherwise `None`.
    pub fn get(&self, buffer_id: BufferId, revision: usize) -> Option<&MarkdownDoc> {
        self.entries.get(&(buffer_id, revision))
    }

    /// Store a parsed `MarkdownDoc` for `(buffer_id, revision)`, evicting the
    /// LRU entry if at capacity.
    pub fn set(&mut self, buffer_id: BufferId, revision: usize, doc: MarkdownDoc) {
        let key = (buffer_id, revision);
        if self.entries.len() >= self.capacity
            && !self.entries.contains_key(&key)
            && let Some(old) = self.order.first().cloned()
        {
            self.order.remove(0);
            self.entries.remove(&old);
        }
        self.entries.insert(key, doc);
        if !self.order.contains(&key) {
            self.order.push(key);
        }
    }

    /// Invalidate all entries for a given buffer (called on buffer close).
    pub fn invalidate_buffer(&mut self, buffer_id: BufferId) {
        let to_remove: Vec<_> = self
            .entries
            .keys()
            .filter(|(bid, _)| *bid == buffer_id)
            .cloned()
            .collect();
        for key in to_remove {
            self.entries.remove(&key);
            if let Some(pos) = self.order.iter().position(|k| *k == key) {
                self.order.remove(pos);
            }
        }
    }
}

impl Default for MarkdownCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_set_roundtrip() {
        let mut cache = MarkdownCache::new();
        assert!(cache.get(BufferId::next(), 0).is_none());

        let doc = MarkdownDoc { blocks: vec![] };
        cache.set(BufferId(1), 0, doc);
        assert!(cache.get(BufferId(1), 0).is_some());
    }

    #[test]
    fn revision_bump_invalidates() {
        let mut cache = MarkdownCache::new();
        let doc = MarkdownDoc { blocks: vec![] };
        cache.set(BufferId(1), 0, doc);
        assert!(cache.get(BufferId(1), 0).is_some());
        assert!(cache.get(BufferId(1), 1).is_none());
    }

    #[test]
    fn lru_eviction() {
        let mut cache = MarkdownCache::new();
        cache.capacity = 2;
        cache.set(BufferId(1), 0, MarkdownDoc { blocks: vec![] });
        cache.set(BufferId(2), 0, MarkdownDoc { blocks: vec![] });
        // Buffer 1 is now LRU. Adding buffer 3 evicts buffer 1.
        cache.set(BufferId(3), 0, MarkdownDoc { blocks: vec![] });
        assert!(cache.get(BufferId(1), 0).is_none());
        assert!(cache.get(BufferId(2), 0).is_some());
        assert!(cache.get(BufferId(3), 0).is_some());
    }
}
