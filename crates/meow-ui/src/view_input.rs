use crate::{luna, view::EditorView, view_editing};
use gpui::{ClipboardItem, Context, KeyDownEvent, Window};
use meow_core::Mode;

impl EditorView {
    /// Returns `true` when any text-input modal, prompt, search bar, or
    /// command bar is open over a preview/editor — in which case bare
    /// printable keys must be routed to the text input, never to the preview
    /// viewport or Vim engine navigation.
    ///
    /// Covers: Theme Picker, Command Palette, Fuzzy Finder (FilePicker),
    /// Live Grep, Command Bar (`:`), Search widget (`/` / `?`), and active
    /// Explorer inline create/rename/delete prompt.
    pub(crate) fn is_text_input_modal_open(&self) -> bool {
        self.theme_picker_open
            || self.palette_open
            || self.session.vim.mode == Mode::FilePicker
            || self.session.vim.mode == Mode::LiveGrep
            || matches!(self.session.vim.mode, Mode::Command)
            || matches!(self.session.vim.mode, Mode::Search { .. })
            || self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| e.prompt.is_some())
    }

    /// Handle a key down on the editor canvas.
    ///
    /// Strict dispatch order (highest priority first):
    ///  1. Focus establishment
    ///  2. Global window chords (Ctrl/Alt modifiers only — never bare printable)
    ///  3. Active text-input modals & prompts (HIGHEST over Preview/Explorer/Home/Editor)
    ///  4. Active File Explorer (only when no inline prompt is open)
    ///  5. Home Screen
    ///  6. Active Preview (only when Mode::Normal and no modal/prompt/search/command bar)
    ///  7. VimEngine
    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        // --- Step 1: Establish focus first so keys are NEVER lost ---
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        // Luna input takeover while the dock is open.
        if self.luna_open {
            luna::composer::handle_luna_input(self, event, cx);
            return;
        }
        // --- Step 2: Global chords (Ctrl/Alt modifiers only) ---
        // Never intercept bare printable keys here. When a text-input modal is
        // open, skip Ctrl+P/N/J/K/W/U so the modal handles them for
        // navigation/editing instead of triggering global window actions.
        if !self.is_text_input_modal_open() {
            if self.handle_global_chords(keystroke, window, cx) {
                return;
            }
        } else {
            // Text-input modal is open: only allow global chords that don't
            // conflict with text input. Skip Ctrl+P/N/J/K/W/U.
            let ctrl = keystroke.modifiers.control;
            let key = keystroke.key.as_str();
            let is_text_nav_chord = ctrl && matches!(key, "p" | "n" | "j" | "k" | "w" | "u");
            if !is_text_nav_chord && self.handle_global_chords(keystroke, window, cx) {
                return;
            }
        }
        // Editing keys (Ctrl+Z/C/X/A/D, Alt+Up/Down, Shift+Alt+Down).
        // Buffer-editing chords never fire while a text-input modal owns the
        // keyboard (e.g. Ctrl+D must page the file picker, not add a cursor).
        if !self.is_text_input_modal_open() && self.handle_editing_keys(keystroke, cx) {
            return;
        }
        // --- Step 3: Active Text-Input Modals & Prompts (HIGHEST PRIORITY) ---
        if self.is_text_input_modal_open() {
            // Dispatch to the appropriate handler based on which modal is open.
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
                // Command bar (`:`) and search widget (`/` `?`): fall through
                // to the Vim engine (step 7), skipping the
                // explorer/home/preview interceptors, so typing, Backspace,
                // Enter and Escape behave exactly like Vim.
            } else if self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| e.prompt.is_some())
            {
                // Explorer inline prompt: dedicated handler so prompt keys
                // never leak into the Vim engine's normal mode.
                self.handle_explorer_prompt_key(event, cx);
                return;
            }
        }
        // --- Step 4: Active File Explorer (only when no inline prompt is open) ---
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
        // --- Step 5: Home Screen — MUST intercept BEFORE VimEngine! ---
        if self.session.workspace.home_screen
            && !matches!(self.session.vim.mode, Mode::Command | Mode::Search { .. })
        {
            self.handle_home_key(keystroke, window, cx);
            // Ensure focus is re-established on the root container so the
            // next key event is never lost.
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
        // --- Step 6: Active Preview — ONLY when no modal/prompt/search/command bar ---
        if self.session.vim.mode == Mode::Normal
            && !self.is_text_input_modal_open()
            && self.is_preview_active()
            && self.handle_preview_keys(keystroke, cx)
        {
            return;
        }
        // --- Clipboard sync: before a paste ---
        if self.should_read_clipboard_on_paste(keystroke)
            && let Some(item) = cx.read_from_clipboard()
            && let Some(text) = item.text()
            && self.last_clipboard_write.as_ref() != Some(&text)
        {
            self.session.vim.external_paste_text = Some(text);
        }
        // --- Step 7: VimEngine (Normal / Insert / Visual / VisualLine / Replace) ---
        if let Some(key_input) = crate::keymap::to_key_input(event) {
            // Sync viewport_rows from the actual visible row count BEFORE
            // handling the key, so ViewportScroll math uses current rows.
            self.session.workspace.viewport_rows = self.screen_rows.max(1);

            let outcome = self.session.handle_key(key_input.to_core_key());
            if outcome.quit {
                cx.quit();
            }
            if let Some(text) = &outcome.clipboard_write
                && self.last_clipboard_write.as_ref() != Some(text)
            {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                self.last_clipboard_write = Some(text.clone());
            }
            if let Some(theme_id) = &outcome.theme_request {
                if theme_id.is_empty() {
                    self.theme_picker_open(cx);
                } else {
                    self.theme_engine.switch(theme_id);
                    self.theme = self.theme_engine.current_theme().clone();
                }
                cx.notify();
            }
            if outcome.config_reload {
                self.reload_config(cx);
            }
            if outcome.config_open_global {
                self.open_config_file(meow_engine::config::global_config_path(), cx);
            }
            if outcome.config_open_local {
                self.init_workspace_config(cx);
            }
            if outcome.saved {
                self.refresh_git_status(cx);
            }
            view_editing::sync_cursor_view(self, window);

            // --- Viewport scroll sync (Phase 3) ---
            if self.session.workspace.take_viewport_scroll_dirty() {
                // An explicit ViewportScroll command (zz/zt/zb/Ctrl-e/...) set
                // viewport_top. Apply it without auto-follow clamp.
                self.session.workspace.scroll_top = self.session.workspace.viewport_top;
            } else {
                // Normal cursor movement: sync_scroll already handles scrolloff
                // with screen_rows (called from sync_cursor_view above). Keep
                // viewport_top in sync with scroll_top.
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
