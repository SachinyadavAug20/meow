//! Source Control commit message input handling.
//!
//! Extracted from `git_sidebar_state.rs` to keep that file under the 300 LOC
//! cap. Handles the commit box's keystrokes (Enter to commit, Backspace,
//! Ctrl+Backspace word delete, Ctrl+V paste) and the `git commit` invocation.

use crate::focus_stack::UiLayer;
use crate::luna::input_editing::{delete_word_backward, paste_into, read_clipboard_string};
use crate::toast::ToastKind;
use crate::view::EditorView;
use gpui::{Context, Keystroke};
use meow_engine::git_panel::git_commit_local;

impl EditorView {
    /// Commit the staged changes with the current commit message input.
    pub(crate) fn git_commit_local(&mut self, cx: &mut Context<Self>) {
        let message = self.git_sidebar.commit_input.trim().to_string();
        if message.is_empty() {
            self.push_toast(
                ToastKind::Warning,
                "Enter a commit message before committing",
                cx,
            );
            return;
        }
        if self.git_sidebar.snapshot.staged.is_empty() {
            self.push_toast(
                ToastKind::Warning,
                "Stage at least one file before committing",
                cx,
            );
            return;
        }
        let Some(root) = self.git_root_dir() else {
            return;
        };
        match git_commit_local(&root, &message) {
            Ok(summary) => {
                let msg = format!("Committed: {summary}");
                self.git_sidebar.commit_input.clear();
                self.git_sidebar.error = None;
                self.git_sidebar.focused_commit = false;
                self.focus_stack.remove(UiLayer::GitCommit);
                self.session.workspace.set_status(msg.clone());
                self.push_toast(ToastKind::Success, msg, cx);
                self.refresh_git_snapshot(cx);
            }
            Err(e) => {
                let msg = format!("Commit failed: {e}");
                self.git_sidebar.error = Some(msg.clone());
                self.git_sidebar.loading = false;
                self.push_toast(ToastKind::Error, msg, cx);
            }
        }
    }

    /// Handle keyboard input in the commit box while the git sidebar is open.
    pub(crate) fn handle_git_commit_input(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "enter" => {
                if !keystroke.modifiers.shift {
                    self.git_commit_local(cx);
                    return true;
                }
                false
            }
            "escape" => {
                self.pop_top_focus_layer(cx);
                true
            }
            "backspace" => {
                self.git_sidebar.commit_input.pop();
                cx.notify();
                true
            }
            // Ctrl+Backspace / Alt+Backspace -> delete previous word (UTF-8 safe).
            key if (keystroke.modifiers.control || keystroke.modifiers.alt)
                && key == "backspace" =>
            {
                if delete_word_backward(&mut self.git_sidebar.commit_input) {
                    cx.notify();
                }
                true
            }
            "space" => {
                self.git_sidebar.commit_input.push(' ');
                cx.notify();
                true
            }
            // Ctrl+V -> paste from clipboard, stripping embedded newlines.
            key if (keystroke.modifiers.control || keystroke.modifiers.platform)
                && !keystroke.modifiers.alt
                && key.eq_ignore_ascii_case("v") =>
            {
                let clipboard = read_clipboard_string(cx);
                let changed = paste_into(&mut self.git_sidebar.commit_input, clipboard, false);
                if changed {
                    cx.notify();
                }
                true
            }
            _ if !keystroke.modifiers.control && !keystroke.modifiers.alt => {
                let text = keystroke
                    .key_char
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or_else(|| (key.chars().count() == 1).then_some(key));
                if let Some(t) = text {
                    for c in t.chars().filter(|c| !c.is_control()) {
                        self.git_sidebar.commit_input.push(c);
                    }
                    cx.notify();
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}
