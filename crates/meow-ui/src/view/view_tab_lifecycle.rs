//! Tab lifecycle actions: cycle, close-other, close-saved.
//!
//! Extracted from `view_actions.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;

impl EditorView {
    /// Cycle to the next (or previous) buffer tab with wraparound.
    /// `delta` of +1 moves forward, -1 moves backward.
    /// Persists the workspace session after switching.
    pub(crate) fn cycle_tab(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.session.workspace.buffers.len();
        if n == 0 {
            return;
        }
        let cur = self.session.workspace.active_buffer as isize;
        let next = (cur + delta).rem_euclid(n as isize) as usize;
        self.session.workspace.active_buffer = next;
        self.session.workspace.home_screen = false;
        self.sync_preview_state(cx);
        self.lsp_open_active_document();
        cx.notify();
        self.persist_workspace_session();
    }

    /// Close all non-active clean (unmodified) tabs. Dirty tabs are kept open
    /// and a status note reports how many were skipped.
    pub(crate) fn close_other_tabs(&mut self, cx: &mut Context<Self>) {
        let active = self.session.workspace.active_buffer;
        let mut closed = 0usize;
        let mut skipped_dirty = 0usize;
        let mut to_close: Vec<usize> = (0..self.session.workspace.buffers.len())
            .filter(|&i| i != active)
            .filter(|&i| !self.session.workspace.buffers[i].dirty)
            .collect();
        to_close.sort_unstable_by(|a, b| b.cmp(a));
        for &idx in &to_close {
            if self.session.workspace.close_buffer_at(idx) {
                closed += 1;
            }
        }
        if let Some(buf) = self.session.workspace.active_buffer()
            && buf.dirty
        {
            skipped_dirty += 1;
        }
        for (i, buf) in self.session.workspace.buffers.iter().enumerate() {
            if i != active && buf.dirty {
                skipped_dirty += 1;
            }
        }
        if skipped_dirty > 0 {
            self.session.workspace.set_status(format!(
                "Closed {closed} tab(s); kept {skipped_dirty} dirty tab(s) open"
            ));
        } else {
            self.session
                .workspace
                .set_status(format!("Closed {closed} other tab(s)"));
        }
        self.sync_preview_state(cx);
        cx.notify();
        self.persist_workspace_session();
    }

    /// Close all clean tabs (including the active one if clean), leaving only
    /// dirty tabs open. Reports how many were closed.
    pub(crate) fn close_saved_tabs(&mut self, cx: &mut Context<Self>) {
        let mut closed = 0usize;
        let mut skipped_dirty = 0usize;
        let mut to_close: Vec<usize> = (0..self.session.workspace.buffers.len())
            .filter(|&i| !self.session.workspace.buffers[i].dirty)
            .collect();
        to_close.sort_unstable_by(|a, b| b.cmp(a));
        for &idx in &to_close {
            if self.session.workspace.close_buffer_at(idx) {
                closed += 1;
            }
        }
        for buf in self.session.workspace.buffers.iter() {
            if buf.dirty {
                skipped_dirty += 1;
            }
        }
        if skipped_dirty > 0 {
            self.session.workspace.set_status(format!(
                "Closed {closed} saved tab(s); kept {skipped_dirty} dirty tab(s) open"
            ));
        } else {
            self.session
                .workspace
                .set_status(format!("Closed {closed} saved tab(s)"));
        }
        self.sync_preview_state(cx);
        cx.notify();
        self.persist_workspace_session();
    }
}
