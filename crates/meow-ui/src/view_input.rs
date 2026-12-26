use crate::{view::EditorView, view_input_vim};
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
            // Skills tab search input takes priority when the Skills tab is
            // active and the search field owns focus.
            if self.luna_ui.tab == crate::luna::dock_tabs::LunaTab::Skills
                && self.luna_ui.focused_luna_field
                    == Some(crate::luna::state::LunaInputField::SkillsSearch)
            {
                self.handle_skills_search_key(event, cx);
                return;
            }
            // Any keystroke into Luna establishes mutual-exclusive focus:
            // the composer owns the keyboard, not the code editor.
            self.luna_ui.composer_focused = true;
            window.focus(&self.focus_handle);
            self.reset_composer_blink(cx);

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
            if key == "enter" {
                // Confirm the filter and unfocus.
                self.outline_filter_focused = false;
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
            && crate::runner_commands::handle_runner_input(self, &event.keystroke, cx)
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
        view_input_vim::handle_vim_engine_key(self, event, window, cx);
        cx.notify();
    }

    /// Handle keyboard input for the Skills tab search field.
    ///
    /// Printable characters append to `skills_search`; Backspace pops;
    /// Escape clears and unfocuses the search field.
    pub(crate) fn handle_skills_search_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut gpui::Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();

        if key == "escape" {
            self.luna_ui.skills_search.clear();
            self.luna_ui.focused_luna_field = None;
            cx.notify();
            return;
        }

        if key == "backspace" {
            self.luna_ui.skills_search.pop();
            cx.notify();
            return;
        }

        if let Some(ch) = keystroke.key_char.as_deref()
            && let Some(c) = ch.chars().next()
            && !c.is_control()
        {
            self.luna_ui.skills_search.push(c);
            cx.notify();
        }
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
