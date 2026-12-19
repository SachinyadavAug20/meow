//! Miscellaneous EditorView commands — moved here from the deleted
//! `view_tasks.rs` so they survive the bottom-drawer removal.
use gpui::{Context, Keystroke};
use meow_core::Mode;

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
    /// `quit`, `help.tutor`, `buffer.new-file`, `buffer.close-tab`.
    pub(crate) fn execute_custom_command(&mut self, command: &str, cx: &mut Context<Self>) {
        match command {
            "w" => {
                self.close_buffer(cx);
            }
            "theme" => {
                self.theme_picker_open(cx);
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
