//! Find & Replace key handling for the Find & Replace overlay.

use gpui::{Context, KeyDownEvent};

use crate::luna::input_editing::{delete_word_backward, paste_into, read_clipboard_string};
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
            self.reset_composer_blink(cx);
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
        if !keystroke.modifiers.control && !keystroke.modifiers.alt {
            let text = keystroke
                .key_char
                .as_deref()
                .filter(|s| !s.is_empty())
                .or_else(|| (key == "space").then_some(" "))
                .or_else(|| (key.chars().count() == 1).then_some(key));
            if let Some(t) = text {
                let mut inserted = false;
                for c in t.chars().filter(|c| !c.is_control()) {
                    if self.find_replace_focus {
                        self.find_replace.replacement.push(c);
                    } else {
                        self.find_replace.query.push(c);
                    }
                    inserted = true;
                }
                if inserted {
                    if !self.find_replace_focus
                        && let Some(buf) = self.session.workspace.active_buffer()
                    {
                        self.find_replace.find_all(buf);
                    }
                    self.reset_composer_blink(cx);
                    cx.notify();
                    return true;
                }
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
            self.reset_composer_blink(cx);
            cx.notify();
            return true;
        }

        // Ctrl+Backspace / Alt+Backspace -> delete previous word (UTF-8 safe).
        if (keystroke.modifiers.control || keystroke.modifiers.alt) && key == "backspace" {
            let target = if self.find_replace_focus {
                &mut self.find_replace.replacement
            } else {
                &mut self.find_replace.query
            };
            let deleted = delete_word_backward(target);
            if deleted
                && !self.find_replace_focus
                && let Some(buf) = self.session.workspace.active_buffer()
            {
                self.find_replace.find_all(buf);
            }
            if deleted {
                self.reset_composer_blink(cx);
                cx.notify();
            }
            return true;
        }

        // Ctrl+V -> paste from clipboard, stripping embedded newlines.
        if (keystroke.modifiers.control || keystroke.modifiers.platform)
            && !keystroke.modifiers.alt
            && key.eq_ignore_ascii_case("v")
        {
            let clipboard = read_clipboard_string(cx);
            let target = if self.find_replace_focus {
                &mut self.find_replace.replacement
            } else {
                &mut self.find_replace.query
            };
            let changed = paste_into(target, clipboard, false);
            if !self.find_replace_focus
                && changed
                && let Some(buf) = self.session.workspace.active_buffer()
            {
                self.find_replace.find_all(buf);
            }
            if changed {
                self.reset_composer_blink(cx);
                cx.notify();
            }
            return true;
        }

        false
    }

    /// Replace the currently selected match with the replacement text.
    pub(crate) fn find_replace_replace_current(&mut self, cx: &mut Context<Self>) {
        let Some(active_index) = self.find_replace.active_index else {
            return;
        };
        let Some(span) = self.find_replace.matches.get(active_index).cloned() else {
            return;
        };
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            let start = buf.pos_to_char_inclusive(span.start);
            let end = buf.pos_to_char_inclusive(span.end);
            buf.replace_range(start, end, &self.find_replace.replacement);
            buf.set_cursor_position(span.end);
        }
        if let Some(buf) = self.session.workspace.active_buffer() {
            self.find_replace.find_all(buf);
        }
        cx.notify();
    }

    /// Replace all matches in the active buffer in a single undo transaction.
    pub(crate) fn find_replace_replace_all(&mut self, cx: &mut Context<Self>) {
        if self.find_replace.matches.is_empty() {
            return;
        }
        let replacement = self.find_replace.replacement.clone();
        let spans = self.find_replace.matches.clone();
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.begin_transaction();
            for span in spans.into_iter().rev() {
                let start = buf.pos_to_char_inclusive(span.start);
                let end = buf.pos_to_char_inclusive(span.end);
                buf.replace_range(start, end, &replacement);
            }
            buf.commit_transaction();
        }
        if let Some(buf) = self.session.workspace.active_buffer() {
            self.find_replace.find_all(buf);
        }
        cx.notify();
    }
}
