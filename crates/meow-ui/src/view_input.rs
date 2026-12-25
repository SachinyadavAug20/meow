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
        // --- Step 1: Establish focus first so keys are NEVER lost ---
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        // --- F1: searchable keybindings reference sheet ---
        // Guard: do not open the keybindings sheet while a text-input modal
        // (runner, palette, save-as, confirm dialog, etc.) is active.
        if event.keystroke.key.as_str() == "f1"
            && !crate::view_inline_edit::is_text_input_modal_open(self)
            && !self.session.is_dialog_open()
        {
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
        if crate::view_inline_edit::maybe_toggle_inline_edit(self, cx, &event.keystroke) {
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
        if self.symbol_picker.open {
            self.handle_symbol_sheet_key(&event.keystroke, cx);
            return;
        }
        // --- Workspace-Wide Symbol Search sheet input (Ctrl+T) ---
        if self.ws_symbol_picker.open {
            self.handle_ws_symbol_picker_key(&event.keystroke, cx);
            return;
        }
        // --- Git Branch Switcher sheet input (Ctrl+Shift+B) ---
        if self.branch_picker.open {
            self.handle_branch_picker_key(&event.keystroke, cx);
            return;
        }
        // --- Snippet picker input ---
        if self.snippet_picker.open {
            self.handle_snippet_picker_key(&event.keystroke, cx);
            return;
        }
        // --- Recent Workspaces switcher input (Ctrl+Shift+R) ---
        if self.recent_picker.open {
            self.handle_recent_picker_key(&event.keystroke, cx);
            return;
        }
        // --- Outline sidebar filter input (when filter header is focused) ---
        if self.outline_filter_focused {
            let key = event.keystroke.key.as_str();
            if key == "escape" {
                self.outline_filter_focused = false;
                self.outline_filter.clear();
                cx.notify();
                return;
            }
            if key == "backspace" {
                self.outline_filter.pop();
                cx.notify();
                return;
            }
            if key.len() == 1 && !key.starts_with(char::is_control) {
                self.outline_filter.push_str(key);
                cx.notify();
                return;
            }
            // Consume all other keys while filter is focused.
            return;
        }
        if self.goto_line_input.is_some() {
            self.handle_goto_line_key(&event.keystroke, cx);
            return;
        }
        // --- Step 2: Global chords (Ctrl/Alt modifiers only) ---
        if !crate::view_inline_edit::is_text_input_modal_open(self) {
            if self.handle_global_chords(&event.keystroke, window, cx) {
                return;
            }
        } else {
            if self.handle_text_input_modal(event, window, cx) {
                return;
            }
        }
        // --- Step 2b: SaveAs text input ---
        if matches!(
            self.session.dialog_state.dialog,
            Some(meow_engine::session_dialog::ConfirmDialog::SaveAs { .. })
        ) && self.handle_save_as_input(event.keystroke.key.as_str(), cx)
        {
            return;
        }
        // --- Step 2c: Command Runner input (when runner input is focused) ---
        if self.runner.open
            && self.runner.focused_input
            && crate::runner_state::handle_runner_input(self, &event.keystroke, cx)
        {
            return;
        }
        // --- Step 2d: Confirmation dialogs ---
        if self.session.is_dialog_open() && self.handle_confirm_dialog_key(event, cx) {
            return;
        }
        // Editing keys (Ctrl+Z/C/X/A/D, Alt+Up/Down, Shift+Alt+Down).
        if !crate::view_inline_edit::is_text_input_modal_open(self)
            && self.handle_editing_keys(&event.keystroke, cx)
        {
            return;
        }
        if self.session.vim.mode == Mode::FileExplorer
            && self
                .session
                .explorer
                .as_ref()
                .is_none_or(|e| e.prompt.is_none())
        {
            self.handle_explorer_key(&event.keystroke, cx);
            return;
        }
        if self.session.workspace.home_screen
            && !matches!(self.session.vim.mode, Mode::Command | Mode::Search { .. })
        {
            self.handle_home_key(&event.keystroke, window, cx);
            window.focus(&self.focus_handle);
            return;
        }
        // --- Quick Open prefix resolution (delegated to view_input_extra) ---
        if self.handle_quick_open_prefix(window, event, cx) {
            return;
        }
        // --- Custom keymaps (.meow/keymaps.toml) ---
        if self.handle_custom_keymaps(&event.keystroke, cx) {
            return;
        }
        // --- Normal-mode overlay keys (preview, clipboard, git hunk) ---
        if self.handle_normal_mode_overlay_keys(&event.keystroke, window, cx) {
            return;
        }
        // --- Marks: `m<char>` sets a path-keyed mark, `'<char>` / `` `<char> `` jumps ---
        if self.session.vim.mode == Mode::Normal
            && crate::view_nav_history::handle_mark_key(self, event.keystroke.key.as_str(), cx)
        {
            return;
        }
        // --- Step 7: VimEngine (Normal / Insert / Visual / VisualLine / Replace) ---
        if let Some(key_input) = crate::keymap::to_key_input(event) {
            // Rename dialog: confirm on Enter, dismiss on Esc (before vim sees
            // the key so no newline is inserted).
            if self.session.completion_state.rename.visible {
                match event.keystroke.key.as_str() {
                    "enter" => {
                        self.confirm_rename(cx, self.session.completion_state.rename.input.clone());
                        return;
                    }
                    "escape" => {
                        self.session.completion_state.rename.dismiss();
                        return;
                    }
                    _ => {}
                }
            }
            // Sync viewport_rows from the actual visible row count BEFORE
            // handling the key, so ViewportScroll math uses current rows.
            // Convert to a core key once; used both for auto-pairs and the engine.
            // `None` means the key is not a meaningful input (e.g. unknown
            // multi-character string) and must not insert a space.
            let Some(core_key) = key_input.to_core_key() else {
                cx.notify();
                return;
            };
            // Completion popup keys (escape / ↑↓ / C-n / C-p / Tab-Enter) are
            // handled before VimEngine so the popup never gets stuck.
            if crate::view_lsp_complete_keys::handle_completion_popup_keys(self, event, cx) {
                return;
            }
            // --- Live : ex-command suggestion dropdown (UI layer only) ---
            // Navigate the suggestion list with Up/Down/C-n/C-p, Tab to
            // complete. Enter and Escape fall through to VimEngine but reset
            // the suggestion index.
            if self.session.vim.mode == Mode::Command {
                let key_str = event.keystroke.key.as_str();
                let ctrl = event.keystroke.modifiers.control;
                if key_str == "down" || (ctrl && key_str == "n") {
                    self.move_ex_suggest_idx(1);
                    cx.notify();
                    return;
                }
                if key_str == "up" || (ctrl && key_str == "p") {
                    self.move_ex_suggest_idx(-1);
                    cx.notify();
                    return;
                }
                if key_str == "tab" {
                    self.apply_ex_suggestion();
                    cx.notify();
                    return;
                }
                if key_str == "enter" || key_str == "escape" {
                    self.ex_suggest_idx = 0;
                }
            }
            // --- Smart auto-pairs (Insert mode, UI layer only; VimEngine untouched) ---
            // Capture `o` / `O` in Normal mode BEFORE the engine runs, so we can
            // add smart indentation after the new line is opened (UI layer only;
            // nvim-oracle engine is untouched).
            let (is_o_below, open_target, open_text) = self.capture_open_line_context(&core_key);
            let prev_line_count = self
                .session
                .workspace
                .active_buffer()
                .map(|b| b.line_count())
                .unwrap_or(0);
            let outcome =
                if let Some(outcome) = view_pairs::handle_insert_pairs(self, core_key.clone()) {
                    outcome
                } else {
                    self.session.handle_key(core_key)
                };
            // Smart auto-indent for `o` / `O` (UI layer only).
            // Only apply when the engine actually transitioned to Insert mode
            // and a new line was added (line count increased).
            if self.session.vim.mode == Mode::Insert
                && let (Some(target_line), Some(text)) = (open_target, open_text)
            {
                let buf = self.session.workspace.active_buffer();
                if let Some(b) = buf
                    && b.line_count() > prev_line_count
                {
                    self.apply_open_line_indent(is_o_below, target_line, &text);
                }
            }
            // Leaving Insert mode must never leave a ghost completion popup.
            if self.session.vim.mode != Mode::Insert {
                self.session.completion_state.completion.dismiss();
            }
            // Keep the shared dirty flag in sync for the OS window-close
            // handler (checked by `on_window_should_close`).
            self.session.dirty_flag.store(
                self.session.workspace.buffers.iter().any(|b| b.dirty),
                std::sync::atomic::Ordering::Relaxed,
            );
            // Signature help on '(' / ',' in Insert mode (char already inserted).
            if self.session.vim.mode == Mode::Insert
                && matches!(event.keystroke.key.as_str(), "(" | ",")
            {
                self.request_signature_at_cursor(cx);
            }
            self.lsp_sync_active_document();
            // Auto-trigger / update / dismiss completion in Insert mode
            // (handled in view_lsp_complete_keys so this file stays small).
            crate::view_lsp_complete_keys::handle_insert_autocomplete(self, cx);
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
