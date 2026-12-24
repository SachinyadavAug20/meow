//! Explorer inline-prompt key handling (new file / new folder / rename /
//! delete confirm), split out of `view_explorer.rs` to keep both files well
//! under the 300 LOC cap.
//!
//! Printable text goes into the prompt buffer via `key_char` so uppercase and
//! shifted symbols work; Backspace deletes, Enter confirms, Escape cancels.
//! Prompt keys never leak into the Vim engine's normal mode.
//!
//! Modifier chords (Ctrl/Alt) are explicitly rejected so they never insert a
//! literal `w`/`t`/`q` into the prompt buffer — they fall through to the global
//! chord handler instead.

use gpui::{Context, KeyDownEvent};

use crate::view::EditorView;

/// Whether the explorer prompt should consume this keystroke.
///
/// Ctrl/Alt chords are rejected (return `false`) so they pass through to the
/// global chord handler instead of inserting a literal `w`/`t`/`q` into the
/// prompt buffer.
pub(crate) fn explorer_prompt_consumes_key(ctrl: bool, alt: bool) -> bool {
    !(ctrl || alt)
}

impl EditorView {
    /// Keys while an inline explorer prompt (new file / new folder / rename /
    /// delete confirm) is open.
    ///
    /// Returns `true` when the keystroke was consumed by the prompt, `false` when
    /// it is a modifier chord (Ctrl/Alt) that should pass through to global
    /// chords (e.g. Ctrl+W closing a scratch tab).
    pub(crate) fn handle_explorer_prompt_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        let ctrl = keystroke.modifiers.control;
        let alt = keystroke.modifiers.alt;

        // Modifier chords never insert into the prompt buffer. Let them pass
        // through to global chords (e.g. Ctrl+W closes a scratch tab).
        if !explorer_prompt_consumes_key(ctrl, alt) {
            return false;
        }

        match key {
            "escape" => {
                if let Some(e) = &mut self.session.explorer {
                    e.prompt = None;
                }
                cx.notify();
                true
            }
            "enter" => {
                let cmd = match (&mut self.session.explorer, &mut self.session.workspace) {
                    (Some(e), ws) => e.prompt_confirm(ws),
                    (None, _) => None,
                };
                if let Some(cmd) = cmd
                    && let meow_core::EditorCommand::OpenFile(path) = cmd
                {
                    self.open_file(path, cx);
                }
                cx.notify();
                true
            }
            "backspace" => {
                if let Some(e) = &mut self.session.explorer {
                    e.prompt_backspace();
                }
                cx.notify();
                true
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
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_prompt_rejects_ctrl_alt_chords() {
        // Ctrl+W must NOT be consumed by the prompt so it can close a scratch tab.
        assert!(!explorer_prompt_consumes_key(true, false));
        // Ctrl+T must NOT be consumed by the prompt.
        assert!(!explorer_prompt_consumes_key(true, false));
        // Alt+anything must NOT be consumed by the prompt.
        assert!(!explorer_prompt_consumes_key(false, true));
        // Ctrl+Alt must NOT be consumed by the prompt.
        assert!(!explorer_prompt_consumes_key(true, true));
        // Plain printable key (no modifiers) IS consumed by the prompt.
        assert!(explorer_prompt_consumes_key(false, false));
    }

    #[test]
    fn explorer_prompt_consumes_plain_key() {
        assert!(explorer_prompt_consumes_key(false, false));
    }
}
