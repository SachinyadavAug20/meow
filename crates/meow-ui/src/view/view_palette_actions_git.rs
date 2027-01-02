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
                        self.session
                            .workspace
                            .set_status(format!("Git stash failed: {e}"));
                        self.push_toast(crate::toast::ToastKind::Error, "Git stash failed", cx);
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
                        self.session
                            .workspace
                            .set_status(format!("Git stash pop failed: {e}"));
                        self.push_toast(crate::toast::ToastKind::Error, "Git stash pop failed", cx);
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
            "luna.toggle-dock" => {
                crate::luna::toggle_luna(self);
                cx.notify();
                true
            }
            "luna.inline-edit" => {
                self.luna_ui.inline_edit_open = true;
                self.luna_ui.inline_edit_input.clear();
                self.reconcile_focus_stack();
                cx.notify();
                true
            }
            "luna.toggle-mode" => {
                self.luna.luna_mode = match self.luna.luna_mode {
                    meow_engine::luna::LunaMode::Controlled => {
                        meow_engine::luna::LunaMode::DirectChat
                    }
                    meow_engine::luna::LunaMode::DirectChat => {
                        meow_engine::luna::LunaMode::Controlled
                    }
                };
                self.session.workspace.set_status(format!(
                    "Luna mode switched to {}",
                    match self.luna.luna_mode {
                        meow_engine::luna::LunaMode::Controlled => "Controlled",
                        meow_engine::luna::LunaMode::DirectChat => "Direct Chat",
                    }
                ));
                cx.notify();
                true
            }
            "luna.open-history" => {
                self.luna_ui.luna_open = true;
                self.luna_ui.history_open = true;
                self.luna_ui.saved_sessions = self.luna.list_saved_sessions();
                self.focus_stack
                    .push(crate::focus_stack::UiLayer::LunaHistory);
                cx.notify();
                true
            }
            "luna.reindex-rag" => {
                crate::luna::rag_worker::spawn_rag_reindex(self, cx);
                true
            }
            "luna.undo-last-edit" => {
                match self.luna.undo_last_edit() {
                    Ok(path) => {
                        crate::luna::composer_context::reload_buffer_at(self, cx, &path);
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("file")
                            .to_string();
                        self.session
                            .workspace
                            .set_status(format!("Luna undid last edit to {name}"));
                        self.push_toast(
                            crate::toast::ToastKind::Info,
                            format!("Luna undid edit: {name}"),
                            cx,
                        );
                    }
                    Err(_) => {
                        self.session
                            .workspace
                            .set_status("No Luna edits to undo".to_string());
                    }
                }
                cx.notify();
                true
            }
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
            "ai.review-branch-diff" => {
                let root = self.session.workspace.root_dir.clone().unwrap_or_default();
                match meow_engine::luna::review_branch_diff(&root) {
                    Ok(prompt) => {
                        self.luna_ui.chat_input = format!("[AI: Review Branch Diff]\n{prompt}");
                        self.luna_ui.luna_open = true;
                        self.focus_luna_pane();
                        self.session
                            .workspace
                            .set_status("AI: Review Branch Diff prepared");
                    }
                    Err(msg) => {
                        self.session.workspace.set_status(msg);
                    }
                }
                self.push_toast(crate::toast::ToastKind::Info, "AI: Review Branch Diff", cx);
                cx.notify();
                true
            }
            "ai.copy-usage-summary" => {
                let summary = meow_engine::luna::load_summary();
                let mut text = String::new();
                text.push_str("AI Usage Summary\n");
                text.push_str(&format!(
                    "  Total turns: {}\n  Prompt tokens: {}\n  Completion tokens: {}\n  Secrets redacted: {}\n",
                    summary.total_turns,
                    summary.total_prompt_tokens,
                    summary.total_completion_tokens,
                    summary.total_secrets_redacted,
                ));
                if !summary.by_provider_model.is_empty() {
                    text.push_str("\nBy provider / model:\n");
                    for (provider_model, s) in &summary.by_provider_model {
                        text.push_str(&format!(
                            "  {provider_model}: {} turns, {} prompt / {} completion tokens, {} redacted\n",
                            s.total_turns,
                            s.total_prompt_tokens,
                            s.total_completion_tokens,
                            s.total_secrets_redacted,
                        ));
                    }
                }
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                self.last_clipboard_write = Some(text);
                self.session
                    .workspace
                    .set_status("AI usage summary copied to clipboard");
                self.push_toast(crate::toast::ToastKind::Info, "AI usage summary copied", cx);
                cx.notify();
                true
            }
            _ => false,
        }
    }
}
