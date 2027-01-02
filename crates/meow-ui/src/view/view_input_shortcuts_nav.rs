//! Navigation and file global shortcut (chord) handlers extracted from
//! `view_input_extra.rs` so that file stays under the LOC cap.
//!
//! Each method returns `true` when the keystroke was consumed.

use crate::view::view_editing;
use crate::{focus_stack::UiLayer, split_state::SplitPane, view::EditorView};
use gpui::{Context, Window};
use meow_engine::session_quit::QuitOutcome;

impl EditorView {
    /// Navigation chords: Ctrl+o / Ctrl+i (jump list), Ctrl+Tab, Alt+1..9.
    pub(crate) fn handle_nav_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        // Ctrl+o / Ctrl+i -> jump list back / forward.
        if keystroke.key == "o" && ctrl && crate::view::view_nav_history::jump_back(self, cx) {
            return true;
        }
        if keystroke.key == "i" && ctrl && crate::view::view_nav_history::jump_forward(self, cx) {
            return true;
        }
        // Ctrl+Tab / Ctrl+Shift+Tab -> next/prev tab.
        if keystroke.key == "tab" && ctrl {
            if keystroke.modifiers.shift {
                self.cycle_tab(-1, cx);
            } else {
                self.cycle_tab(1, cx);
            }
            view_editing::sync_cursor_view(self, window);
            return true;
        }
        // Alt+1..9 -> switch tab 1..9.
        if keystroke.modifiers.alt
            && let Some(key_char) = keystroke.key_char.as_deref()
            && key_char.len() == 1
            && key_char
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit() && c != '0')
        {
            let Some(digit) = key_char.chars().next().and_then(|c| c.to_digit(10)) else {
                return true;
            };
            let idx = digit as usize - 1;
            if idx < self.session.workspace.buffers.len() {
                self.session.workspace.active_buffer = idx;
                self.session.workspace.home_screen = false;
                self.sync_preview_state(cx);
                view_editing::sync_cursor_view(self, window);
            }
            cx.notify();
            return true;
        }
        false
    }

    /// File chords: Ctrl+w / Ctrl+q / Ctrl+s / Ctrl+Shift+T / Ctrl+F11 /
    /// Ctrl+/ / Ctrl+H.
    pub(crate) fn handle_file_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        // Bare F11 -> toggle Zen Mode (not gated on Ctrl).
        if keystroke.key == "f11" {
            self.toggle_zen_mode(cx);
            return true;
        }
        if ctrl {
            match keystroke.key.as_str() {
                "w" => {
                    // Ctrl+W in Normal mode with a split active switches the
                    // focused pane (Left <-> Right). Otherwise it closes the tab.
                    if self.split.enabled
                        && !self.luna_ui.luna_open
                        && matches!(self.session.vim.mode, meow_core::Mode::Normal)
                    {
                        match self.split.active_pane {
                            SplitPane::Left => self.focus_secondary_pane(),
                            SplitPane::Right => self.focus_editor_pane(),
                        }
                        cx.notify();
                        return true;
                    }
                    self.close_buffer(cx);
                    return true;
                }
                "q" => {
                    // Ctrl+Q -> :qa behavior: quit all tabs, refusing if any are dirty.
                    match self.session.resolve_quit_all(false) {
                        QuitOutcome::ExitApp => cx.quit(),
                        QuitOutcome::Ignore => {}
                        _ => {}
                    }
                    return true;
                }
                "s" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+S -> Save As dialog.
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
                        cx.notify();
                        return true;
                    }
                }
                "s" => {
                    // Ctrl+S -> save.
                    if let Some(buf) = self.session.workspace.active_buffer() {
                        if buf.path.is_none() {
                            // Untitled scratch buffer: open SaveAs dialog.
                            self.session.dialog_state.dialog =
                                Some(meow_engine::session_dialog::ConfirmDialog::SaveAs {
                                    buffer_id: buf.id,
                                    input: String::new(),
                                    cursor: 0,
                                    error: None,
                                    after_save: None,
                                });
                            cx.notify();
                            return true;
                        }
                        if let Some(buf) = self.session.workspace.active_buffer_mut() {
                            if self.trim_trailing_whitespace
                                && buf.language != meow_core::Language::Markdown
                            {
                                buf.trim_trailing_whitespace();
                            }
                            match buf.save() {
                                Ok(()) => {
                                    // Post-save hooks.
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
                                    // Keep dirty = true (buf.save() doesn't
                                    // clear dirty on error).
                                }
                            }
                        }
                    }
                    return true;
                }
                "t" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+T -> reopen closed tab.
                    self.reopen_closed_tab(cx);
                    return true;
                }
                "/" => {
                    // Ctrl+/ -> toggle line comment.
                    crate::view::view_comments::toggle_line_comment(self, cx);
                    return true;
                }
                "h" => {
                    // Ctrl+H -> toggle Find & Replace overlay.
                    self.find_replace_open = !self.find_replace_open;
                    if self.find_replace_open {
                        let buf = self.session.workspace.active_buffer();
                        if let Some(buf) = buf {
                            self.find_replace.find_all(buf);
                        }
                        self.focus_stack.push(UiLayer::FindReplace);
                    } else {
                        self.focus_stack.remove(UiLayer::FindReplace);
                    }
                    cx.notify();
                    return true;
                }
                _ => {}
            }
        }
        false
    }
}
