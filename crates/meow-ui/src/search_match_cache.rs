use meow_core::BufferId;

/// Cache of the search match count annotation `[current/total]`.
///
/// Keyed by `(buffer_id, revision, pattern, cursor_line, cursor_col)` so
/// rendering during an active search never re-scans the whole file unless one
/// of those changes.
pub(crate) struct SearchMatchCache {
    buffer_id: BufferId,
    revision: usize,
    pattern: String,
    cursor_line: usize,
    cursor_col: usize,
    info: Option<String>,
}

impl SearchMatchCache {
    pub(crate) fn new() -> Self {
        Self {
            buffer_id: BufferId(0),
            revision: 0,
            pattern: String::new(),
            cursor_line: 0,
            cursor_col: 0,
            info: None,
        }
    }

    /// Returns the cached annotation if the key matches, otherwise `None`.
    pub(crate) fn get(
        &self,
        buffer_id: BufferId,
        revision: usize,
        pattern: &str,
        cursor_line: usize,
        cursor_col: usize,
    ) -> Option<&str> {
        if self.buffer_id == buffer_id
            && self.revision == revision
            && self.pattern == pattern
            && self.cursor_line == cursor_line
            && self.cursor_col == cursor_col
        {
            self.info.as_deref()
        } else {
            None
        }
    }

    /// Store the computed annotation for the current key.
    pub(crate) fn set(
        &mut self,
        buffer_id: BufferId,
        revision: usize,
        pattern: String,
        cursor_line: usize,
        cursor_col: usize,
        info: Option<String>,
    ) {
        self.buffer_id = buffer_id;
        self.revision = revision;
        self.pattern = pattern;
        self.cursor_line = cursor_line;
        self.cursor_col = cursor_col;
        self.info = info;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_miss_when_key_changes() {
        let mut cache = SearchMatchCache::new();
        let bid = BufferId(1);
        assert!(cache.get(bid, 0, "pat", 0, 0).is_none());
        cache.set(bid, 0, "pat".to_string(), 0, 0, Some("1/3".to_string()));
        assert_eq!(cache.get(bid, 0, "pat", 0, 0), Some("1/3"));
        // Different pattern → miss.
        assert!(cache.get(bid, 0, "other", 0, 0).is_none());
        // Different revision → miss.
        assert!(cache.get(bid, 1, "pat", 0, 0).is_none());
        // Different cursor → miss.
        assert!(cache.get(bid, 0, "pat", 1, 0).is_none());
    }
}
