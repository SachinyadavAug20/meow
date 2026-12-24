//! Text-input modal key handling extracted from `view_input.rs` to keep
//! that file under the LOC cap.

use crate::view::EditorView;
use gpui::{Context, KeyDownEvent, Window};
use meow_core::Mode;

impl EditorView {
    /// Handle text-input modal (theme picker, palette, file picker, live grep,
    /// explorer prompt, find & replace) key input. Returns `true` if consumed.
    pub(crate) fn handle_text_input_modal(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if crate::view_inline_edit::is_text_input_modal_open(self) {
            if self.theme_picker_open {
                if self.handle_theme_picker_key(event, window, cx) {
                    return true;
                }
            } else if self.palette_open {
                if crate::view_palette::handle_palette_key(self, event, cx) {
                    window.focus(&self.focus_handle);
                    return true;
                }
            } else if matches!(self.session.vim.mode, Mode::FilePicker) {
                if self.handle_file_picker_nav(&event.keystroke, cx) {
                    return true;
                }
            } else if matches!(self.session.vim.mode, Mode::LiveGrep) {
                self.handle_live_grep_key(&event.keystroke, window, cx);
                return true;
            } else if matches!(self.session.vim.mode, Mode::Command | Mode::Search { .. }) {
                // Command bar and search widget fall through to Vim engine.
            } else if self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| e.prompt.is_some())
            {
                // Ctrl/Alt chords are not consumed by the prompt (they pass
                // through to global chords, e.g. Ctrl+W closes a scratch tab).
                if self.handle_explorer_prompt_key(event, cx) {
                    return true;
                }
            } else if self.find_replace_open && self.handle_find_replace_key(event, cx) {
                return true;
            }
        }
        false
    }
}
