//! Custom keymap handling and file picker navigation.
//! Kept separate so `view_input_extra.rs` stays under 300 LOC.

use gpui::{Context, Keystroke};

use crate::view::EditorView;

impl EditorView {
    /// Check custom keymap bindings (.meow/keymaps.toml) before dispatching to
    /// the vim engine. Returns `true` if a custom command was matched and run.
    pub(crate) fn handle_custom_keymaps(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        // Check custom bindings before dispatching to the vim engine.
        let key_str = keystroke.key.as_str();
        let key_char = keystroke.key_char.as_deref().unwrap_or(key_str);
        let vim_mode = self.session.vim.mode;
        let mode_str = match vim_mode {
            meow_core::Mode::Normal => "normal",
            meow_core::Mode::Insert => "insert",
            meow_core::Mode::Visual | meow_core::Mode::VisualLine => "visual",
            meow_core::Mode::Replace => "replace",
            meow_core::Mode::Command => "command",
            meow_core::Mode::Search { .. } => "command",
            meow_core::Mode::FilePicker => "picker",
            meow_core::Mode::FileExplorer => "explorer",
            meow_core::Mode::LiveGrep => "grep",
        };
        if self.session.workspace.home_screen || self.theme_picker_open || self.palette_open {
            return false;
        }
        let Some(cmd) = self
            .custom_keymaps
            .iter()
            .find(|km| km.mode == mode_str && (km.keys == key_str || km.keys == key_char))
        else {
            return false;
        };
        let command = cmd.command.clone();
        self.execute_custom_command(&command, cx);
        cx.notify();
        true
    }

    /// Handle Fuzzy Finder / Quick Open navigation.
    ///
    /// Consumes ONLY navigation keys: `↑`/`↓`, `PageUp`/`PageDown`, and
    /// `Ctrl+J/K/N/P/D/U` (checked via `modifiers.control`). Bare `j`, `k`
    /// and `G` are deliberately NOT consumed so filenames like `keymap.rs`,
    /// `Cargo.lock` or `json` stay typeable. All other keys return `false`
    /// so the engine handles them via
    /// [`meow_engine::session::EditorSession::handle_key`].
    ///
    /// The picker renders at most 14 rows, so the selection is clamped to
    /// `0..=13` to match the engine's clamp in `handle_file_picker_key`.
    pub(crate) fn handle_file_picker_nav(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        let ctrl = keystroke.modifiers.control;
        let sel = &mut self.session.vim.file_picker_selected;
        let consumed = match key {
            "down" => {
                *sel = (*sel + 1).min(13);
                true
            }
            "up" => {
                *sel = sel.saturating_sub(1);
                true
            }
            "pagedown" => {
                *sel = (*sel + 7).min(13);
                true
            }
            "pageup" => {
                *sel = sel.saturating_sub(7);
                true
            }
            "j" | "n" if ctrl => {
                *sel = (*sel + 1).min(13);
                true
            }
            "k" | "p" if ctrl => {
                *sel = sel.saturating_sub(1);
                true
            }
            "d" if ctrl => {
                *sel = (*sel + 7).min(13);
                true
            }
            "u" if ctrl => {
                *sel = sel.saturating_sub(7);
                true
            }
            _ => false,
        };
        if consumed {
            self.file_picker_scroll_handle.scroll_to_item(*sel);
            cx.notify();
        }
        consumed
    }
}
