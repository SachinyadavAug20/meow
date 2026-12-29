//! Multi-cursor key handling and accessors for [`EditorSession`].
//!
//! Extracted from `session.rs` to keep that file under the 300 LOC cap.

use crate::session::EditorSession;
use meow_core::{EditorCommand, KeyInput, Mode, Position};

use crate::multi_cursor::{
    add_next_occurrence, collapse_to_primary, select_all_occurrences, toggle_cursor_at,
};
use meow_core::multi_cursor::MultiCursor;

impl EditorSession {
    /// Handle multi-cursor gestures in Normal/Visual mode.
    ///
    /// Returns `Some(cmds)` when the key was a multi-cursor gesture (consumed),
    /// or `None` when the key should be delegated to the Vim engine.
    pub(crate) fn handle_multi_cursor_key(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let buf = self.workspace.active_buffer_mut()?;
        if self.multi_cursor.is_none() {
            self.multi_cursor = Some(MultiCursor::single(buf.cursor_position()));
        }
        let mc = self.multi_cursor.as_mut()?;
        match key {
            KeyInput::Ctrl('d') => {
                add_next_occurrence(buf, mc);
                Some(vec![])
            }
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                let pos = buf.cursor_position();
                collapse_to_primary(buf, mc, pos);
                if self.vim.mode == Mode::Visual {
                    Some(vec![EditorCommand::SetMode(Mode::Normal)])
                } else {
                    Some(vec![])
                }
            }
            _ => None,
        }
    }

    /// Ensure multi-cursor state exists, initialized to a single cursor at the
    /// current buffer cursor position.
    pub fn multi_cursor_ensure(&mut self) {
        let Self {
            workspace,
            multi_cursor,
            ..
        } = self;
        let Some(buf) = workspace.active_buffer_mut() else {
            return;
        };
        if multi_cursor.is_none() {
            *multi_cursor = Some(MultiCursor::single(buf.cursor_position()));
        }
    }

    /// Select the next occurrence of the current word/selection (`Ctrl+D`).
    pub fn multi_cursor_add_next(&mut self) {
        let Self {
            workspace,
            multi_cursor,
            ..
        } = self;
        let Some(buf) = workspace.active_buffer_mut() else {
            return;
        };
        if multi_cursor.is_none() {
            *multi_cursor = Some(MultiCursor::single(buf.cursor_position()));
        }
        let Some(mc) = multi_cursor.as_mut() else {
            return;
        };
        add_next_occurrence(buf, mc);
    }

    /// Select every occurrence of the current word/selection (`Ctrl+Shift+L`).
    pub fn multi_cursor_select_all(&mut self) {
        let Self {
            workspace,
            multi_cursor,
            ..
        } = self;
        let Some(buf) = workspace.active_buffer_mut() else {
            return;
        };
        if multi_cursor.is_none() {
            *multi_cursor = Some(MultiCursor::single(buf.cursor_position()));
        }
        let Some(mc) = multi_cursor.as_mut() else {
            return;
        };
        select_all_occurrences(buf, mc);
    }

    /// Toggle a secondary cursor at `pos` (`Alt+Click`).
    pub fn multi_cursor_toggle_at(&mut self, pos: Position) {
        let Self {
            workspace,
            multi_cursor,
            ..
        } = self;
        let Some(buf) = workspace.active_buffer_mut() else {
            return;
        };
        if multi_cursor.is_none() {
            *multi_cursor = Some(MultiCursor::single(buf.cursor_position()));
        }
        let Some(mc) = multi_cursor.as_mut() else {
            return;
        };
        toggle_cursor_at(buf, mc, pos);
    }

    /// Collapse all cursors back to a single primary cursor at the current
    /// buffer position.
    pub fn multi_cursor_collapse(&mut self) {
        let Self {
            workspace,
            multi_cursor,
            ..
        } = self;
        let Some(mc) = multi_cursor.as_mut() else {
            return;
        };
        let Some(buf) = workspace.active_buffer_mut() else {
            return;
        };
        let pos = buf.cursor_position();
        collapse_to_primary(buf, mc, pos);
    }

    /// Returns the current multi-cursor state, if any.
    pub fn multi_cursor(&self) -> Option<&MultiCursor> {
        self.multi_cursor.as_ref()
    }
}
