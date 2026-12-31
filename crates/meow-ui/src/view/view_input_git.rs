//! `gb` (git blame) and `gp` (hunk popover) key handling for Normal mode.
//!
//! Runs `git blame` / `git diff` on a background thread and surfaces results
//! in the status bar or a floating hunk popover. Kept separate from
//! `view_input_nav.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::{Context, Window};
use meow_core::Mode;
use meow_engine::git_blame::{fetch_blame_line, fetch_hunk_at_line};
use meow_engine::vim::PendingKey;

impl EditorView {
    /// Handle `g`-pending `gb` (git blame current line) and `gp` (preview hunk
    /// at cursor). Runs the blocking `git` call on a background thread so the
    /// UI never blocks.
    ///
    /// Returns `true` if a `gb`/`gp` sequence was consumed.
    pub(crate) fn handle_g_pending_keys(
        &mut self,
        keystroke: &gpui::Keystroke,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.session.vim.mode != Mode::Normal {
            return false;
        }
        let key_str = keystroke.key.as_str();
        let is_blame = key_str == "b";
        let is_hunk = key_str == "p";
        if !is_blame && !is_hunk {
            return false;
        }
        if !matches!(self.session.vim.pending, PendingKey::G) {
            return false;
        }
        self.session.vim.pending = PendingKey::None;
        self.session.vim.count = None;

        let Some(buf) = self.session.workspace.active_buffer() else {
            self.session
                .workspace
                .set_status("No buffer open".to_string());
            cx.notify();
            return true;
        };
        let Some(path) = buf.path.as_deref() else {
            self.session
                .workspace
                .set_status("No file path".to_string());
            cx.notify();
            return true;
        };
        let Some(root) = self.session.workspace.root_dir.as_deref() else {
            self.session
                .workspace
                .set_status("No workspace root".to_string());
            cx.notify();
            return true;
        };
        let root = root.to_path_buf();
        let rel_path = path
            .strip_prefix(root.as_path())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.to_string_lossy().to_string());
        let line_1based = buf.cursor_position().line + 1;

        if is_blame {
            self.handle_g_blame(&root, &rel_path, line_1based, cx);
        } else {
            self.handle_g_hunk(&root, &rel_path, line_1based, cx);
        }
        true
    }

    /// Run `git blame` for the current line in the background and show the
    /// result in the status bar.
    pub(crate) fn handle_g_blame(
        &mut self,
        root: &std::path::Path,
        rel_path: &str,
        line_1based: usize,
        cx: &mut Context<Self>,
    ) {
        let root = root.to_path_buf();
        let rel_path = rel_path.to_string();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { fetch_blame_line(&root, &rel_path, line_1based) })
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    match result {
                        Ok(info) => {
                            view.git_blame_info = Some(info.clone());
                            let short = &info.commit[..7.min(info.commit.len())];
                            view.session.workspace.set_status(format!(
                                "Git blame: {short} · {} · {} · {}",
                                info.author, info.date, info.summary
                            ));
                        }
                        Err(e) => {
                            view.session.workspace.set_status(format!("Git blame: {e}"));
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Run `git diff` hunk extraction for the current line in the background
    /// and open the hunk popover.
    pub(crate) fn handle_g_hunk(
        &mut self,
        root: &std::path::Path,
        rel_path: &str,
        line_1based: usize,
        cx: &mut Context<Self>,
    ) {
        let root = root.to_path_buf();
        let rel_path = rel_path.to_string();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { fetch_hunk_at_line(&root, &rel_path, line_1based) })
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    match result {
                        Ok(Some(lines)) => {
                            view.git_hunk_lines = lines;
                            view.git_hunk_popover_open = true;
                        }
                        Ok(None) => {
                            view.session
                                .workspace
                                .set_status("No Git hunk at cursor".to_string());
                        }
                        Err(e) => {
                            view.session.workspace.set_status(format!("Git hunk: {e}"));
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}
