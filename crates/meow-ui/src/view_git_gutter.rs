//! `GitGutterState` — per-buffer uncommitted diff indicators held on
//! `EditorView`.
//!
//! `git_changes` maps each open file path to its per-line `GitLineChange`
//! (added / modified / deleted-below), computed off the UI thread via
//! `meow_engine::git_gutter`. The map is repopulated asynchronously whenever a
//! buffer is opened, saved, or reloaded after a Luna diff.

use std::collections::HashMap;
use std::path::PathBuf;

use gpui::Context;

use crate::view::EditorView;
use meow_engine::git_gutter::{GitLineChange, compute_line_diff, fetch_head_content};

/// Per-file live git diff gutter state.
pub(crate) struct GitGutterState {
    /// `path` → 0-based current-line index → `GitLineChange`.
    pub(crate) git_changes: HashMap<PathBuf, HashMap<usize, GitLineChange>>,
}

impl GitGutterState {
    pub(crate) fn new() -> Self {
        Self {
            git_changes: HashMap::new(),
        }
    }

    /// Remove the cached diff for `path` (e.g. when the buffer is closed).
    pub(crate) fn remove(&mut self, path: &std::path::Path) {
        self.git_changes.remove(path);
    }
}

impl Default for GitGutterState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorView {
    /// Asynchronously refresh the live git gutter for the active buffer against
    /// `HEAD`. Runs the diff off the UI thread so painting never blocks.
    pub(crate) fn refresh_git_gutter_for_active_buffer(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let Some(path) = buf.path.as_deref() else {
            return;
        };
        let current_text: String = (0..buf.line_count())
            .filter_map(|l| buf.line_str(l))
            .collect::<Vec<_>>()
            .join("\n");
        let path = path.to_path_buf();
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_this, cx| {
            let head = match fetch_head_content(&root, &path) {
                Some(head) => head,
                None => {
                    let view = match weak.upgrade() {
                        Some(v) => v,
                        None => return,
                    };
                    view.update(cx, |view, cx| {
                        view.git_gutter.remove(&path);
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            let changes = compute_line_diff(&head, &current_text);
            let view = match weak.upgrade() {
                Some(v) => v,
                None => return,
            };
            let path_clone = path.clone();
            view.update(cx, |view, cx| {
                if changes.is_empty() {
                    view.git_gutter.git_changes.remove(&path_clone);
                } else {
                    view.git_gutter.git_changes.insert(path_clone, changes);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
