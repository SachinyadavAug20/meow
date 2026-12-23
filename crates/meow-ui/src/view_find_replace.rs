//! Find & Replace key handling for the Find & Replace overlay.

use gpui::{Context, KeyDownEvent};

use crate::view::EditorView;

impl EditorView {
    /// Handle keyboard input while the Find & Replace overlay is open.
    ///
    /// Esc closes the overlay, Enter jumps to the next match, printable
    /// characters append to the Find query (re-finding on every keystroke),
    /// and Backspace removes the last character.
    pub(crate) fn handle_find_replace_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();

        // Esc -> close overlay.
        if key == "escape" {
            self.find_replace_open = false;
            self.find_replace.active_index = None;
            cx.notify();
            return true;
        }

        // Enter -> next match.
        if key == "enter" {
            self.find_replace.next_match();
            cx.notify();
            return true;
        }

        // Printable characters -> append to Find query and re-find.
        if let Some(ch) = keystroke.key_char.as_deref()
            && !ch.is_empty()
            && !keystroke.modifiers.control
            && !keystroke.modifiers.alt
        {
            let c = ch.chars().next().unwrap_or('\0');
            if c != '\0' && c != '\n' && c != '\r' {
                self.find_replace.query.push(c);
                if let Some(buf) = self.session.workspace.active_buffer() {
                    self.find_replace.find_all(buf);
                }
                cx.notify();
                return true;
            }
        }

        // Backspace -> remove last char from query and re-find.
        if key == "backspace" {
            self.find_replace.query.pop();
            if let Some(buf) = self.session.workspace.active_buffer() {
                self.find_replace.find_all(buf);
            }
            cx.notify();
            return true;
        }

        false
    }
}
