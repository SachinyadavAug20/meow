//! Extra EditorView input handling — global chords that work everywhere.
//!
//! Kept separate so `view_input.rs` stays under 300 LOC. The individual chord
//! handler groups live in `view_input_shortcuts.rs`.

use crate::view::EditorView;
use gpui::{Context, Keystroke, Window};

impl EditorView {
    /// Global chords: font zoom, quick open, toggles, git, navigation, file
    /// ops. Returns `true` if the keystroke was consumed.
    pub(crate) fn handle_global_chords(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.handle_font_zoom_chords(keystroke, cx) {
            return true;
        }
        if self.handle_quick_open_chords(keystroke, cx) {
            return true;
        }
        if self.handle_toggle_chords(keystroke, cx) {
            return true;
        }
        if self.handle_git_chords(keystroke, cx) {
            return true;
        }
        if self.handle_nav_chords(keystroke, window, cx) {
            return true;
        }
        if self.handle_file_chords(keystroke, cx) {
            return true;
        }
        false
    }
}
