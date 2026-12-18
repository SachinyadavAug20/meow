//! Explorer inline-prompt key handling (new file / new folder / rename /
//! delete confirm), split out of `view_explorer.rs` to keep both files well
//! under the 300 LOC cap.

use gpui::{Context, KeyDownEvent};

use crate::view::EditorView;

impl EditorView {
    /// Keys while an inline explorer prompt (new file / new folder / rename /
    /// delete confirm) is open. Printable text goes into the prompt buffer via
    /// `key_char` so uppercase and shifted symbols work; Backspace deletes,
    /// Enter confirms, Escape cancels. Prompt keys never leak into the Vim
    /// engine's normal mode.
    pub(crate) fn handle_explorer_prompt_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                if let Some(e) = &mut self.session.explorer {
                    e.prompt = None;
                }
                cx.notify();
            }
            "enter" => {
                let cmd = match (self.session.explorer.as_mut(), &mut self.session.workspace) {
                    (Some(e), ws) => e.prompt_confirm(ws),
                    (None, _) => None,
                };
                if let Some(cmd) = cmd
                    && let meow_core::EditorCommand::OpenFile(path) = cmd
                {
                    self.open_file(path, cx);
                }
                cx.notify();
            }
            "backspace" => {
                if let Some(e) = &mut self.session.explorer {
                    e.prompt_backspace();
                }
                cx.notify();
            }
            _ => {
                // Printable text from `key_char` (uppercase, shifted symbols);
                // fall back to a bare single-character key.
                let text = keystroke
                    .key_char
                    .as_deref()
                    .filter(|t| !t.is_empty())
                    .or_else(|| (key.len() == 1).then_some(key));
                if let Some(text) = text
                    && let Some(e) = &mut self.session.explorer
                {
                    for c in text.chars().filter(|c| !c.is_control()) {
                        e.prompt_char(c);
                    }
                    cx.notify();
                }
            }
        }
    }
}
