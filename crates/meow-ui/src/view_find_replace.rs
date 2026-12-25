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

        // Tab -> toggle focus between Find and Replace inputs.
        if key == "tab" && !keystroke.modifiers.control && !keystroke.modifiers.alt {
            self.find_replace_focus = !self.find_replace_focus;
            cx.notify();
            return true;
        }

        // Esc -> close overlay.
        if key == "escape" {
            self.find_replace_open = false;
            self.find_replace.active_index = None;
            cx.notify();
            return true;
        }

        // Enter -> next match (Find) or replace current (Replace).
        if key == "enter" {
            if self.find_replace_focus {
                self.find_replace_replace_current(cx);
            } else {
                self.find_replace.next_match();
            }
            cx.notify();
            return true;
        }

        // Printable characters -> append to focused query and re-find.
        if let Some(ch) = keystroke.key_char.as_deref()
            && !ch.is_empty()
            && !keystroke.modifiers.control
            && !keystroke.modifiers.alt
        {
            let c = ch.chars().next().unwrap_or('\0');
            if c != '\0' && c != '\n' && c != '\r' {
                if self.find_replace_focus {
                    self.find_replace.replacement.push(c);
                } else {
                    self.find_replace.query.push(c);
                    if let Some(buf) = self.session.workspace.active_buffer() {
                        self.find_replace.find_all(buf);
                    }
                }
                cx.notify();
                return true;
            }
        }

        // Backspace -> remove last char from focused query and re-find.
        if key == "backspace" {
            if self.find_replace_focus {
                self.find_replace.replacement.pop();
            } else {
                self.find_replace.query.pop();
                if let Some(buf) = self.session.workspace.active_buffer() {
                    self.find_replace.find_all(buf);
                }
            }
            cx.notify();
            return true;
        }

        false
    }

    /// Replace the currently selected match with the replacement text.
    pub(crate) fn find_replace_replace_current(&mut self, _cx: &mut Context<Self>) {
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let Some(active_index) = self.find_replace.active_index else {
            return;
        };
        let matches = &self.find_replace.matches;
        if active_index >= matches.len() {
            return;
        }
        let span = matches[active_index].clone();
        let start = buf.pos_to_char_inclusive(span.start);
        let end = buf.pos_to_char_inclusive(span.end);
        buf.replace_range(start, end, &self.find_replace.replacement);
        buf.set_cursor_position(span.end);
    }
}
