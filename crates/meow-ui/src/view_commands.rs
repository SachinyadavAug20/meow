//! Miscellaneous EditorView commands — moved here from the deleted
//! `view_tasks.rs` so they survive the bottom-drawer removal.
use gpui::{Context, Keystroke};
use meow_core::Mode;
use meow_engine::session::SessionOutcome;
use meow_engine::session_dialog::ConfirmDialog;

use crate::view::EditorView;

impl EditorView {
    /// Returns true if the key is a paste (`p`/`P`) in Normal or Visual mode,
    /// which should check the OS clipboard for external content.
    pub(crate) fn should_read_clipboard_on_paste(&self, keystroke: &Keystroke) -> bool {
        let key = keystroke.key.as_str();
        matches!(key, "p" | "P")
            && matches!(
                self.session.vim.mode,
                Mode::Normal | Mode::Visual | Mode::VisualLine
            )
    }

    /// Execute a custom keymap command string.
    ///
    /// Supports: `w` (save), `theme` (picker), `config` (global config),
    /// `find_files`, `live_grep`, `toggle_explorer`, `command_palette`,
    /// `quit`, `help.tutor`, `buffer.new-file`, `buffer.close-tab`,
    /// `file.save-as`, `tab.close-other-tabs`, `tab.close-all-saved-tabs`.
    pub(crate) fn execute_custom_command(&mut self, command: &str, cx: &mut Context<Self>) {
        match command {
            "w" => {
                // w (save): save the active buffer, opening SaveAs for untitled
                // scratch buffers. Matches the command's docstring.
                if let Some(buf) = self.session.workspace.active_buffer() {
                    if buf.path.is_none() {
                        self.session.dialog_state.dialog = Some(ConfirmDialog::SaveAs {
                            buffer_id: buf.id,
                            input: String::new(),
                            cursor: 0,
                            error: None,
                            after_save: None,
                        });
                        self.focus_stack.push(crate::focus_stack::UiLayer::Dialog(
                            crate::focus_stack::DialogKind::SaveAs,
                        ));
                        cx.notify();
                    } else if let Some(buf) = self.session.workspace.active_buffer_mut() {
                        match buf.save() {
                            Ok(()) => {
                                self.session.workspace.set_status("Saved".to_string());
                                self.session.workspace.build_file_tree();
                                self.refresh_git_status(cx);
                                self.lsp_save_active_document();
                                self.persist_workspace_session();
                            }
                            Err(e) => {
                                let msg = format!("Save failed: {e}");
                                self.session.workspace.set_status(msg.clone());
                                self.push_toast(crate::toast::ToastKind::Error, msg, cx);
                            }
                        }
                    }
                }
                cx.notify();
            }
            "file.save-as" => {
                if let Some(buf) = self.session.workspace.active_buffer() {
                    let input = buf
                        .path
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let cursor = input.chars().count();
                    self.session.dialog_state.dialog =
                        Some(meow_engine::session_dialog::ConfirmDialog::SaveAs {
                            buffer_id: buf.id,
                            input,
                            cursor,
                            error: None,
                            after_save: None,
                        });
                    self.focus_stack.push(crate::focus_stack::UiLayer::Dialog(
                        crate::focus_stack::DialogKind::SaveAs,
                    ));
                    cx.notify();
                }
            }
            "tab.close-other-tabs" => {
                self.session
                    .execute_close_other_tabs(&mut SessionOutcome::default());
                cx.notify();
            }
            "tab.close-all-saved-tabs" => {
                let active_id = self.session.workspace.active_buffer().map(|b| b.id);
                let active_idx = self.session.workspace.active_buffer;
                let mut closed_count: usize = 0;
                for i in (0..self.session.workspace.buffers.len()).rev() {
                    if i == active_idx || self.session.workspace.buffers[i].dirty {
                        continue;
                    }
                    self.session.workspace.buffers.remove(i);
                    closed_count += 1;
                }
                if closed_count > 0 {
                    if let Some(id) = active_id
                        && let Some(pos) = self
                            .session
                            .workspace
                            .buffers
                            .iter()
                            .position(|b| b.id == id)
                    {
                        self.session.workspace.active_buffer = pos;
                    } else if self.session.workspace.active_buffer
                        >= self.session.workspace.buffers.len()
                    {
                        self.session.workspace.active_buffer =
                            self.session.workspace.buffers.len().saturating_sub(1);
                    }
                    self.session
                        .workspace
                        .set_status(format!("Closed {closed_count} tab(s)"));
                }
                cx.notify();
            }
            "theme" => {
                self.theme_picker_open(cx);
            }
            "settings" => {
                crate::view_settings::open_settings(self, cx);
            }
            "config" => {
                self.open_config_file(meow_engine::config::global_config_path(), cx);
            }
            "find_files" => {
                self.open_file_picker(cx);
            }
            "live_grep" => {
                self.open_live_grep(cx);
            }
            "toggle_explorer" => {
                self.toggle_sidebar(cx);
            }
            "command_palette" => {
                self.palette_open(cx);
            }
            "quit" => {
                cx.quit();
            }
            "help.tutor" => {
                self.open_tutor_buffer(cx);
            }
            "buffer.new-file" => {
                self.new_scratch(cx);
            }
            "buffer.close-tab" => {
                self.close_buffer(cx);
            }
            _ => {
                self.session
                    .workspace
                    .set_status(format!("Unknown command: {command}"));
            }
        }
    }
}
