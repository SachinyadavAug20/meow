use crate::{view::EditorView, view_editing, view_pairs};
use gpui::{Context, KeyDownEvent, Window};
use meow_core::Mode;
impl EditorView {
    /// Handle key down on the editor canvas.
    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let key_str = keystroke.key.as_str();
        // --- Step 1: Establish focus first so keys are NEVER lost ---
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        // --- F1: searchable keybindings reference sheet ---
        if key_str == "f1" {
            crate::overlays_keybindings::open_keybindings_sheet(self, cx);
            return;
        }
        // --- Keybindings sheet input while open ---
        if self.keybindings_open
            && crate::overlays_keybindings::handle_keybindings_key(self, event, cx)
        {
            return;
        }
        // --- Step 1b: Ctrl+K inline quick-edit bar (toggle) ---
        // Open/close the inline edit bar. Takes priority so the bar works with
        // the Luna dock closed or open.
        if crate::view_inline_edit::maybe_toggle_inline_edit(self, cx, keystroke) {
            return;
        }
        // While the inline edit bar is open, intercept all keys: Escape closes,
        // Enter submits, everything else edits `inline_edit_input`.
        if self.luna_ui.inline_edit_open {
            let _ = crate::view_inline_edit::handle_inline_edit_key(self, event, cx);
            return;
        }
        // Luna input takeover while the dock is open.
        if self.luna_ui.luna_open {
            // A focused custom clarifying-answer field takes priority.
            if self.luna_ui.custom_qid.is_some()
                && crate::luna::composer_input::handle_luna_question_input(self, event, cx)
            {
                return;
            }
            // Settings panel input takes priority when open.
            if self.luna_ui.settings_open
                && crate::luna::composer_input::handle_luna_settings_input(self, event, cx)
            {
                return;
            }
            crate::luna::composer_input::handle_luna_input(self, event, cx);
            return;
        }
        // --- Go-to-Symbol sheet input (Ctrl+Shift+O) ---
        if self.symbol_picker.open && self.handle_symbol_sheet_key(keystroke, cx) {
            return;
        }
        // --- Workspace-Wide Symbol Search sheet input (Ctrl+T) ---
        if self.ws_symbol_picker.open && self.handle_ws_symbol_picker_key(keystroke, cx) {
            return;
        }
        // --- Recent Workspaces switcher input (Ctrl+Shift+R) ---
        if self.recent_picker.open && self.handle_recent_picker_key(keystroke, cx) {
            return;
        }
        // --- Command Runner drawer input (Ctrl+`) ---
        if self.runner.open && crate::runner_state::handle_runner_input(self, keystroke, cx) {
            return;
        }
        // --- Git sidebar commit input ---
        if self.handle_git_keys(keystroke, cx) {
            return;
        }
        // --- Step 2: Global chords (Ctrl/Alt modifiers only) ---
        if !crate::view_inline_edit::is_text_input_modal_open(self) {
            if self.handle_global_chords(keystroke, window, cx) {
                return;
            }
        } else {
            // Text-input modal is open: only allow global chords that don't
            // conflict with text input. Skip Ctrl+P/N/J/K/W/U.
            let ctrl = keystroke.modifiers.control;
            let is_text_nav_chord = ctrl && matches!(key_str, "p" | "n" | "j" | "k" | "w" | "u");
            if !is_text_nav_chord && self.handle_global_chords(keystroke, window, cx) {
                return;
            }
        }
        // --- Step 2b: Confirmation dialogs ---
        if self.session.is_dialog_open() && self.handle_confirm_dialog_key(event, cx) {
            return;
        }
        // Editing keys (Ctrl+Z/C/X/A/D, Alt+Up/Down, Shift+Alt+Down).
        if !crate::view_inline_edit::is_text_input_modal_open(self)
            && self.handle_editing_keys(keystroke, cx)
        {
            return;
        }
        if crate::view_inline_edit::is_text_input_modal_open(self) {
            if self.theme_picker_open {
                if self.handle_theme_picker_key(event, window, cx) {
                    return;
                }
            } else if self.palette_open {
                if crate::view_palette::handle_palette_key(self, event, cx) {
                    window.focus(&self.focus_handle);
                    return;
                }
            } else if matches!(self.session.vim.mode, Mode::FilePicker) {
                if self.handle_file_picker_nav(keystroke, cx) {
                    return;
                }
            } else if matches!(self.session.vim.mode, Mode::LiveGrep) {
                self.handle_live_grep_key(keystroke, window, cx);
                return;
            } else if matches!(self.session.vim.mode, Mode::Command | Mode::Search { .. }) {
                // Command bar and search widget fall through to Vim engine.
            } else if self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| e.prompt.is_some())
            {
                self.handle_explorer_prompt_key(event, cx);
                return;
            } else if self.find_replace_open && self.handle_find_replace_key(event, cx) {
                return;
            }
        }
        if self.session.vim.mode == Mode::FileExplorer
            && self
                .session
                .explorer
                .as_ref()
                .is_none_or(|e| e.prompt.is_none())
        {
            self.handle_explorer_key(keystroke, cx);
            return;
        }
        if self.session.workspace.home_screen
            && !matches!(self.session.vim.mode, Mode::Command | Mode::Search { .. })
        {
            self.handle_home_key(keystroke, window, cx);
            window.focus(&self.focus_handle);
            return;
        }
        // --- Quick Open prefix resolution (delegated to view_input_extra) ---
        if self.handle_quick_open_prefix(window, event, cx) {
            return;
        }
        // --- Custom keymaps (.meow/keymaps.toml) ---
        if self.handle_custom_keymaps(keystroke, cx) {
            return;
        }
        // --- Normal-mode overlay keys (preview, clipboard, git hunk) ---
        if self.handle_normal_mode_overlay_keys(keystroke, window, cx) {
            return;
        }
        // --- Marks: `m<char>` sets a path-keyed mark, `'<char>` / `` `<char> `` jumps ---
        if self.session.vim.mode == Mode::Normal
            && crate::view_nav_history::handle_mark_key(self, key_str, cx)
        {
            return;
        }
        // --- Step 7: VimEngine (Normal / Insert / Visual / VisualLine / Replace) ---
        if let Some(key_input) = crate::keymap::to_key_input(event) {
            // Rename dialog: confirm on Enter, dismiss on Esc (before vim sees
            // the key so no newline is inserted).
            if self.session.completion_state.rename.visible {
                match key_str {
                    "Enter" => {
                        self.confirm_rename(cx, self.session.completion_state.rename.input.clone());
                        return;
                    }
                    "Escape" => {
                        self.session.completion_state.rename.dismiss();
                        return;
                    }
                    _ => {}
                }
            }
            // SaveAs text input: route keys to edit the input path before vim
            // sees them (printable chars, Backspace, Delete, Left/Right,
            // Home/End, Enter, Esc).
            if matches!(
                self.session.dialog_state.dialog,
                Some(meow_engine::session_dialog::ConfirmDialog::SaveAs { .. })
            ) && self.handle_save_as_input(key_str, cx)
            {
                return;
            }
            // Sync viewport_rows from the actual visible row count BEFORE
            // handling the key, so ViewportScroll math uses current rows.
            self.session.workspace.viewport_rows = self.screen_rows.max(1);
            // Convert to a core key once; used both for auto-pairs and the engine.
            let core_key = key_input.to_core_key();

            // --- Smart auto-pairs (Insert mode, UI layer only; VimEngine untouched) ---
            let outcome =
                if let Some(outcome) = view_pairs::handle_insert_pairs(self, core_key.clone()) {
                    outcome
                } else {
                    self.session.handle_key(core_key)
                };
            // Keep the shared dirty flag in sync for the OS window-close
            // handler (checked by `on_window_should_close`).
            self.session.dirty_flag.store(
                self.session.workspace.buffers.iter().any(|b| b.dirty),
                std::sync::atomic::Ordering::Relaxed,
            );
            // Signature help on '(' / ',' in Insert mode (char already inserted).
            if self.session.vim.mode == Mode::Insert && matches!(key_str, "(" | ",") {
                self.request_signature_at_cursor(cx);
            }
            // Keep LSP documents in sync and dispatch pending LSP actions
            // (`gd`, `K`, `]d`, `[d`) set by the engine.
            self.lsp_sync_active_document();
            // Auto-trigger completion in Insert mode on trigger characters
            // (`.`, `:`, `/`, `::`, `->`) or when the current identifier token
            // reaches 2+ chars. Zero-LSP local fallback provides instant
            // IntelliSense when no server is running.
            if self.session.vim.mode == Mode::Insert {
                // Gather all needed buffer info under one immutable borrow,
                // then release it before mutating completion state.
                let (should_trigger, comp_open, _start_col, _cur_col, token) = self
                    .get_buffer()
                    .map_or((false, false, 0, 0, String::new()), |buf| {
                        let pos = buf.cursor_position();
                        let line = buf.line_str(pos.line).unwrap_or_default();
                        let comp_open = self.session.completion_state.completion.is_open();
                        if line.is_empty() || pos.col == 0 {
                            return (false, comp_open, 0, 0, String::new());
                        }
                        let last = line.chars().nth(pos.col.saturating_sub(1)).unwrap_or(' ');
                        let trigger_char = matches!(last, '.' | ':' | '/');
                        let trigger_seq = pos.col >= 2 && {
                            let end = pos.col.min(line.chars().count());
                            let suffix: String =
                                line.chars().skip(end.saturating_sub(2)).take(2).collect();
                            suffix == "::" || suffix == "->"
                        };
                        let mut start = pos.col.min(line.chars().count());
                        while start > 0 {
                            let c = line.chars().nth(start - 1).unwrap();
                            if c.is_alphanumeric() || c == '_' {
                                start -= 1;
                            } else {
                                break;
                            }
                        }
                        let token_len = pos.col - start;
                        let token: String = line.chars().skip(start).take(token_len).collect();
                        (
                            trigger_char || trigger_seq || token_len >= 2,
                            comp_open,
                            start,
                            pos.col,
                            token,
                        )
                    });
                if should_trigger && !comp_open {
                    self.request_completion_at_cursor(cx);
                } else if comp_open {
                    // Live-filter the open popup as the user types.
                    self.session
                        .completion_state
                        .completion
                        .update_prefix(token);
                }
            }
            self.lsp_dispatch_pending(cx);
            EditorView::handle_key_outcome(self, outcome, window, cx);
            view_editing::sync_cursor_view(self, window);
            // --- Viewport scroll sync (Phase 3) ---
            if self.session.workspace.take_viewport_scroll_dirty() {
                self.session.workspace.scroll_top = self.session.workspace.viewport_top;
            } else {
                self.session.workspace.viewport_top = self.session.workspace.scroll_top;
            }
        }
        cx.notify();
    }
}
#[cfg(test)]
mod tests {
    /// Caret regression guard: modal_shell.rs must not contain the fake pipe
    /// cursor formatting `format!("{} |", ...)`.
    #[test]
    fn query_text_div_has_no_fake_pipe_cursor() {
        let source = include_str!("modal_shell.rs");
        assert!(
            !source.contains("format!(\"{} |\""),
            "modal_shell.rs must not contain fake pipe cursor formatting in code"
        );
    }
}
