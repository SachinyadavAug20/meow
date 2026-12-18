use crate::vim::VimEngine;
use crate::workspace::Workspace;
use crate::workspace_edits::apply_edit;
use crate::workspace_search::find_next_match;
use meow_core::{Buffer, EditorCommand, Mode, Position, Selection};
use std::path::Path;

impl Workspace {
    /// Apply an editor command to the workspace / active buffer.
    pub fn apply_command(
        &mut self,
        vim: &mut VimEngine,
        selection: &mut Selection,
        cmd: EditorCommand,
    ) -> Option<Position> {
        match cmd {
            EditorCommand::InsertText(text) => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let new_pos = buf.insert_str(pos, &text);
                Some(new_pos)
            }
            EditorCommand::InsertNewline => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                buf.insert_str(pos, "\n");
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteBackward => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                if pos.col > 0 {
                    let char_idx = buf.pos_to_char_inclusive(pos);
                    buf.delete_range(char_idx.saturating_sub(1), char_idx);
                    Some(buf.char_to_pos(char_idx.saturating_sub(1)))
                } else {
                    Some(buf.cursor_position())
                }
            }
            EditorCommand::DeleteForward => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                buf.delete_range(char_idx, char_idx + 1);
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteToEndOfLine => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let char_idx = buf.pos_to_char(pos);
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if char_idx < line_len {
                    buf.delete_range(char_idx, line_len);
                }
                Some(buf.cursor_position())
            }
            EditorCommand::SaveBuffer => {
                let buf = self.active_buffer_mut()?;
                if let Err(e) = buf.save() {
                    self.set_status(format!("Save failed: {e}"));
                } else {
                    self.set_status("Saved".to_string());
                }
                None
            }
            EditorCommand::SaveBufferAs(path) => {
                let buf = self.active_buffer_mut()?;
                match buf.save_as(path) {
                    Ok(()) => self.set_status("Saved".to_string()),
                    Err(e) => self.set_status(format!("Save failed: {e}")),
                }
                None
            }
            EditorCommand::OpenFile(path) => {
                self.open_file(&path);
                None
            }
            EditorCommand::CloseBuffer => {
                self.close_active_buffer();
                None
            }
            EditorCommand::SwitchBuffer(idx) => {
                self.switch_buffer(idx);
                None
            }
            EditorCommand::NextBuffer => {
                self.next_buffer();
                None
            }
            EditorCommand::PrevBuffer => {
                self.prev_buffer();
                None
            }
            EditorCommand::ToggleSidebar => {
                self.toggle_sidebar();
                None
            }
            EditorCommand::SetRelativeNumbers(enabled) => {
                self.set_relative_numbers(enabled);
                None
            }
            EditorCommand::SetWrap(enabled) => {
                self.wrap = enabled;
                None
            }
            EditorCommand::ToggleWrap => {
                self.wrap = !self.wrap;
                None
            }
            EditorCommand::SetMinimap(enabled) => {
                self.minimap = enabled;
                None
            }
            EditorCommand::Undo => {
                if let Some(b) = self.active_buffer_mut() {
                    b.undo();
                }
                None
            }
            EditorCommand::Redo => {
                if let Some(b) = self.active_buffer_mut() {
                    b.redo();
                }
                None
            }
            EditorCommand::SetMode(mode) => {
                let was_input = matches!(vim.mode, Mode::Insert | Mode::Replace);
                vim.mode = mode;
                if was_input
                    && matches!(mode, Mode::Normal)
                    && let Some(buf) = self.active_buffer_mut()
                {
                    let pos = buf.cursor_position();
                    let line_len = buf.line_len(pos.line).unwrap_or(0);
                    let new_col = pos.col.saturating_sub(1).min(line_len.saturating_sub(1));
                    buf.set_cursor_position(Position {
                        line: pos.line,
                        col: new_col,
                    });
                }
                None
            }
            EditorCommand::LineUndo => {
                if let Some(b) = self.active_buffer_mut() {
                    b.line_undo();
                }
                None
            }
            EditorCommand::FileInfo => {
                if let Some(buf) = self.active_buffer() {
                    let line_count = buf.line_count();
                    let title = buf.title();
                    let modified = if buf.dirty { " [Modified]" } else { "" };
                    self.set_status(format!(
                        "\"{}\" {} lines{}{}/{}",
                        title, line_count, modified, line_count, line_count
                    ));
                }
                None
            }
            EditorCommand::MoveCursor(dir, count) => {
                let buf = self.active_buffer_mut()?;
                let mut pos = buf.cursor_position();
                for _ in 0..count {
                    pos = buf.move_cursor(pos, dir);
                }
                buf.set_cursor_position(pos);
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    let start = selection.anchor.line.min(pos.line);
                    let end = selection.anchor.line.max(pos.line);
                    vim.visual_range = Some((start, end));
                    Selection::new(selection.anchor, pos)
                } else {
                    Selection::caret(pos)
                };
                *selection = sel;
                Some(pos)
            }
            EditorCommand::MoveCursorTo(pos) => {
                let buf = self.active_buffer_mut()?;
                buf.set_cursor_position(pos);
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    Selection::new(selection.anchor, pos)
                } else {
                    Selection::caret(pos)
                };
                *selection = sel;
                Some(pos)
            }
            EditorCommand::FindNext { forward } => {
                let buf = self.active_buffer_mut()?;
                let pattern = if matches!(vim.mode, Mode::Search { .. }) {
                    vim.search_buf.as_str()
                } else {
                    vim.last_search
                        .as_ref()
                        .map(|(p, _)| p.as_str())
                        .unwrap_or("")
                };
                if pattern.is_empty() {
                    return None;
                }
                let pos = buf.cursor_position();
                let case_override = if matches!(vim.mode, Mode::Search { .. }) {
                    vim.search_force_ic
                } else {
                    None
                };
                let new_pos = find_next_match(buf, pattern, pos, forward, case_override)?;
                buf.set_cursor_position(new_pos);
                let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                    Selection::new(selection.anchor, new_pos)
                } else {
                    Selection::caret(new_pos)
                };
                *selection = sel;
                Some(new_pos)
            }
            _ => apply_edit(self, vim, selection, cmd),
        }
    }

    /// Switch to buffer tab at `idx` (0-based, clamped).
    pub fn switch_buffer(&mut self, idx: usize) {
        if self.buffers.is_empty() {
            return;
        }
        self.home_screen = false;
        self.active_buffer = idx.min(self.buffers.len() - 1);
    }

    /// Close buffer at `idx`, reindexing the active buffer if needed.
    /// Returns `true` if a buffer was closed, `false` if none existed.
    pub fn close_buffer_at(&mut self, idx: usize) -> bool {
        if self.buffers.is_empty() || idx >= self.buffers.len() {
            return false;
        }
        self.buffers.remove(idx);
        if self.buffers.is_empty() {
            self.buffers.push(Buffer::empty());
            self.active_buffer = 0;
            self.home_screen = true;
            return true;
        }
        if self.active_buffer > idx {
            // The active tab shifted left with the removed entry.
            self.active_buffer -= 1;
        }
        if self.active_buffer >= self.buffers.len() {
            self.active_buffer = self.buffers.len() - 1;
        }
        true
    }

    /// If the only open buffer is an unmodified empty scratch buffer, replace
    /// it with the given file buffer so `scratch` never pollutes the tab bar.
    /// Returns the index of the new buffer.
    pub fn open_file_replacing_scratch(&mut self, path: &Path) -> usize {
        if let Some(idx) = self
            .buffers
            .iter()
            .position(|b| b.path.as_deref() == Some(path))
        {
            self.active_buffer = idx;
            self.home_screen = false;
            return idx;
        }
        if self.buffers.len() == 1 {
            let b = &self.buffers[0];
            if b.path.is_none() && b.line_count() <= 1 && !b.dirty {
                let mut new_buf = match Buffer::from_file(path) {
                    Ok(buf) => buf,
                    Err(_) => return self.active_buffer,
                };
                new_buf.dirty = false;
                self.buffers[0] = new_buf;
                self.active_buffer = 0;
                self.home_screen = false;
                return 0;
            }
        }
        match Buffer::from_file(path) {
            Ok(buffer) => {
                self.active_buffer = self.buffers.len();
                self.buffers.push(buffer);
                self.home_screen = false;
                self.active_buffer
            }
            Err(_) => self.active_buffer,
        }
    }
}
