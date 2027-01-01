//! Active snippet tab-stop session for the editor.
//!
//! Owns a single in-progress snippet insertion: the expanded text, the ordered
//! tab stops, and the current stop. Used by Insert-mode `Tab`/`Shift+Tab` to
//! step through stops and by `Esc` to exit the session cleanly. The caller
//! (EditorView) applies the computed selection to `session.selection`.

use meow_core::snippets::indent_snippet_body;
use meow_core::{Buffer, Position, Selection};
use meow_engine::snippets::{SnippetTemplate, parse_tab_stops};

/// An active snippet session: a snippet has been inserted and the user is
/// stepping through its tab stops with `Tab` / `Shift+Tab`.
#[derive(Debug, Clone)]
pub struct SnippetSession {
    /// The parsed template (expanded text + stops).
    pub template: SnippetTemplate,
    /// Rope char index in the buffer where the snippet was inserted.
    pub base_char: usize,
    /// Index into `template.stops` of the current stop.
    pub current: usize,
}

impl SnippetSession {
    /// Insert `body` at the buffer's current cursor position, parsing tab stops
    /// and starting a session with the first tab stop selected. `base_indent`
    /// is the leading whitespace of the cursor line, applied to multi-line
    /// snippet bodies so they align with the surrounding code.
    ///
    /// Returns `Some(session)` when the snippet has at least one stop (the
    /// caller should track it for `Tab`/`Shift+Tab`/`Esc`), or `None` when the
    /// body had no stops (plain text inserted, no session needed).
    pub fn start(buf: &mut Buffer, body: &str, base_indent: &str) -> Option<Self> {
        let template = parse_tab_stops(body);
        let indented = indent_snippet_body(&template.expanded, base_indent);
        if template.stops.is_empty() {
            // No stops: insert plain text, no session.
            let pos = buf.cursor_position();
            let char_idx = buf.pos_to_char(pos);
            buf.rope.insert(char_idx, &indented);
            buf.dirty = true;
            buf.revision += 1;
            return None;
        }
        let pos = buf.cursor_position();
        let char_idx = buf.pos_to_char(pos);
        buf.rope.insert(char_idx, &indented);
        buf.dirty = true;
        buf.revision += 1;
        let end = char_idx + indented.chars().count();
        buf.set_cursor_position(buf.char_to_pos(end));
        Some(Self {
            template,
            base_char: char_idx,
            current: 0,
        })
    }

    /// Move to the next tab stop (wrapping to the first after the last).
    pub fn next_stop(&mut self) {
        if self.template.stops.is_empty() {
            return;
        }
        self.current = (self.current + 1) % self.template.stops.len();
    }

    /// Move to the previous tab stop (wrapping to the last before the first).
    pub fn prev_stop(&mut self) {
        if self.template.stops.is_empty() {
            return;
        }
        self.current = self.current.saturating_sub(1);
        if self.current >= self.template.stops.len() {
            self.current = self.template.stops.len() - 1;
        }
    }

    /// The current stop's absolute char range `(start, end)` in the buffer.
    pub fn current_stop_range(&self) -> Option<(usize, usize)> {
        let stop = self.template.stops.get(self.current)?;
        let start = self.base_char + stop.char_range.start;
        let end = self.base_char + stop.char_range.end;
        Some((start, end))
    }

    /// The current stop count.
    pub fn stop_count(&self) -> usize {
        self.template.stops.len()
    }

    /// Collapse the session to a caret at the current stop start (exit).
    pub fn exit_pos(&self, buf: &Buffer) -> Position {
        let start = self
            .current_stop_range()
            .map(|(s, _)| s)
            .unwrap_or(self.base_char);
        buf.char_to_pos(start)
    }
}

/// Build a `Selection` highlighting the given stop range, anchored at start
/// with head at end (typing replaces the selected text).
pub fn stop_selection(buf: &Buffer, start_char: usize, end_char: usize) -> Selection {
    let start = buf.char_to_pos(start_char);
    let end = buf.char_to_pos(end_char.min(buf.len_chars()));
    Selection::new(start, end)
}
