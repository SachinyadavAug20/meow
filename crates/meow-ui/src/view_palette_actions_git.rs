//! Command Palette actions for git and Luna commands.
//!
//! Extracted from `view_palette_actions.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::{ClipboardItem, Context};

impl EditorView {
    /// Execute git-related palette commands.
    pub(crate) fn palette_execute_git(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        match id {
            "git.blame-line" => {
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
                self.handle_g_blame(&root, &rel_path, line_1based, cx);
                true
            }
            "git.preview-hunk" => {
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
                self.handle_g_hunk(&root, &rel_path, line_1based, cx);
                true
            }
            _ => false,
        }
    }

    /// Execute git stash and branch switcher palette commands.
    pub(crate) fn palette_execute_git_stash_branch(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            "git.switch-branch" => {
                self.open_branch_picker(cx);
                true
            }
            "git.stash-push" => {
                let root = self.session.workspace.root_dir.clone().unwrap_or_default();
                match meow_engine::git_branches::git_stash_push(&root, None) {
                    Ok(msg) => {
                        self.session.workspace.set_status(msg.clone());
                        self.push_toast(crate::toast::ToastKind::Success, msg, cx);
                    }
                    Err(e) => {
                        self.session.workspace.set_status(e.clone());
                        self.push_toast(crate::toast::ToastKind::Error, e, cx);
                    }
                }
                cx.notify();
                true
            }
            "git.stash-pop" => {
                let root = self.session.workspace.root_dir.clone().unwrap_or_default();
                match meow_engine::git_branches::git_stash_pop(&root) {
                    Ok(msg) => {
                        self.session.workspace.set_status(msg.clone());
                        self.push_toast(crate::toast::ToastKind::Success, msg, cx);
                    }
                    Err(e) => {
                        self.session.workspace.set_status(e.clone());
                        self.push_toast(crate::toast::ToastKind::Error, e, cx);
                    }
                }
                cx.notify();
                true
            }
            _ => false,
        }
    }

    /// Execute Luna-related palette commands.
    pub(crate) fn palette_execute_luna(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        match id {
            "luna.export-markdown" => {
                let md = self.luna.export_session_markdown();
                cx.write_to_clipboard(ClipboardItem::new_string(md.clone()));
                self.last_clipboard_write = Some(md);
                self.session
                    .workspace
                    .set_status("Copied chat Markdown to clipboard");
                self.push_toast(crate::toast::ToastKind::Info, "Copied chat Markdown", cx);
                cx.notify();
                true
            }
            _ => false,
        }
    }
}
