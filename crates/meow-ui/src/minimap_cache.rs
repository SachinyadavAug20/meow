//! `MinimapCache` — single-entry cache of minimap line signatures, keyed by
//! `(buffer_id, revision)`. Cursor-movement frames (`j`/`k`/`h`/`l`, scroll)
//! do not change `buffer_id` or `revision`, so they hit the cache and return
//! the stored signatures with zero allocations and zero tokenization.
//! Invalidated only when the buffer switches or is edited (revision bump).

use crate::minimap::LineSig;
use meow_core::BufferId;

#[cfg(test)]
use crate::minimap_layout::compute_line_sigs;

/// Single-entry cache of minimap line signatures, keyed by `(buffer_id,
/// revision)`.
#[derive(Default)]
pub(crate) struct MinimapCache {
    buffer_id: Option<BufferId>,
    revision: usize,
    sigs: Vec<LineSig>,
}

impl MinimapCache {
    /// Returns the cached signatures if `(buffer_id, revision)` still matches,
    /// otherwise `None`.
    pub(crate) fn sigs_for(&self, buffer_id: BufferId, revision: usize) -> Option<&[LineSig]> {
        if self.buffer_id == Some(buffer_id) && self.revision == revision {
            Some(&self.sigs)
        } else {
            None
        }
    }

    /// Store signatures for `(buffer_id, revision)`, replacing any prior entry.
    pub(crate) fn set_sigs(&mut self, buffer_id: BufferId, revision: usize, sigs: Vec<LineSig>) {
        self.buffer_id = Some(buffer_id);
        self.revision = revision;
        self.sigs = sigs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf_with(lines: &[&str]) -> (BufferId, meow_core::Buffer) {
        let id = BufferId::next();
        let mut buf = meow_core::Buffer::empty();
        buf.insert_str(meow_core::Position::origin(), &lines.join("\n"));
        (id, buf)
    }

    #[test]
    fn cache_returns_cached_when_unchanged() {
        let (id, buf) = buf_with(&["fn foo() {}", "let x = 1;", ""]);
        let hi = meow_engine::syntax::Highlighter::default();
        let mut c = MinimapCache::default();
        let sigs = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        c.set_sigs(id, buf.revision, sigs.clone());
        assert_eq!(c.sigs_for(id, buf.revision).unwrap(), sigs.as_slice());
    }

    #[test]
    fn cache_invalidates_on_revision_bump() {
        let (id, mut buf) = buf_with(&["fn foo() {}", "let x = 1;"]);
        let hi = meow_engine::syntax::Highlighter::default();
        let mut c = MinimapCache::default();
        let s1 = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        c.set_sigs(id, buf.revision, s1);
        buf.revision += 1;
        let s2 = compute_line_sigs(buf.line_count(), &buf, &hi, meow_core::Language::Rust);
        c.set_sigs(id, buf.revision, s2.clone());
        assert!(c.sigs_for(id, buf.revision - 1).is_none());
        assert_eq!(c.sigs_for(id, buf.revision).unwrap(), s2.as_slice());
    }

    #[test]
    fn cache_invalidates_on_buffer_switch() {
        let (a, ba) = buf_with(&["line A"]);
        let (b, bb) = buf_with(&["line B"]);
        let hi = meow_engine::syntax::Highlighter::default();
        let mut c = MinimapCache::default();
        let sa = compute_line_sigs(ba.line_count(), &ba, &hi, meow_core::Language::Rust);
        c.set_sigs(a, ba.revision, sa);
        assert!(c.sigs_for(b, bb.revision).is_none());
        assert!(c.sigs_for(a, ba.revision).is_some());
    }
}
