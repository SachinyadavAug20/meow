use crate::vim::VimEngine;
use crate::workspace::Workspace;
use crate::workspace_edits::apply_edit;
use meow_core::{Buffer, EditorCommand, Mode, MoveDirection, Position, Selection};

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
            EditorCommand::DeleteBackward => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                if pos.col > 0 {
                    let char_idx = buf.pos_to_char_inclusive(pos);
                    buf.delete_range(char_idx.saturating_sub(1), char_idx);
                    Some(buf.char_to_pos(char_idx.saturating_sub(1)))
                } else if pos.line > 0 {
                    // Join current line onto the previous line by deleting the
                    // newline at the end of `pos.line - 1`. Cursor lands at the
                    // join point (end of the previous line's text).
                    let prev_line = pos.line - 1;
                    let prev_line_len = buf.line_len(prev_line).unwrap_or(0);
                    let newline_idx = buf.pos_to_char_inclusive(Position {
                        line: prev_line,
                        col: prev_line_len,
                    });
                    buf.delete_range(newline_idx, newline_idx + 1);
                    Some(buf.char_to_pos(newline_idx))
                } else {
                    // (0, 0): safe no-op.
                    Some(buf.cursor_position())
                }
            }
            EditorCommand::DeleteForward => {
                let buf = self.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if pos.col < line_len {
                    let char_idx = buf.pos_to_char(pos);
                    buf.delete_range(char_idx, char_idx + 1);
                    Some(buf.cursor_position())
                } else if pos.col == line_len && pos.line + 1 < buf.line_count() {
                    // Join the next line onto the current line by deleting the
                    // newline at EOL. Cursor stays at the join point.
                    let newline_idx = buf.pos_to_char_inclusive(pos);
                    buf.delete_range(newline_idx, newline_idx + 1);
                    Some(buf.char_to_pos(newline_idx))
                } else {
                    Some(buf.cursor_position())
                }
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
            EditorCommand::SetScrolloff(value) => {
                self.set_scrolloff(value);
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
            EditorCommand::EndUndoTransaction => {
                if let Some(buf) = self.active_buffer_mut() {
                    buf.commit_transaction();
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
                // Sticky desired_col: vertical motions preserve desired_col
                // across blank/shorter lines ($ sets usize::MAX).
                let is_vert = matches!(
                    dir,
                    MoveDirection::Up
                        | MoveDirection::Down
                        | MoveDirection::HalfPageUp
                        | MoveDirection::HalfPageDown
                        | MoveDirection::PageUp
                        | MoveDirection::PageDown
                );
                if is_vert {
                    if let Some(d) = vim.desired_col {
                        let m = buf.line_len(pos.line).unwrap_or(0).saturating_sub(1);
                        pos.col = if d == usize::MAX { m } else { d.min(m) };
                    }
                } else {
                    vim.desired_col = Some(if dir == MoveDirection::LineEnd {
                        usize::MAX
                    } else {
                        pos.col
                    });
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
    /// Records the closed tab (path + cursor) so `Ctrl+Shift+T` can reopen it.
    /// Returns `true` if a buffer was closed, `false` if none existed.
    pub fn close_buffer_at(&mut self, idx: usize) -> bool {
        if self.buffers.is_empty() || idx >= self.buffers.len() {
            return false;
        }
        // Record the closed tab before removing, so `Ctrl+Shift+T` can reopen it.
        let removed = self.buffers.remove(idx);
        if let Some(path) = removed.path.clone()
            && !path.as_os_str().is_empty()
        {
            let pos = removed.cursor_position();
            if self.closed_tabs.iter().any(|(p, _, _)| p == &path) {
                self.closed_tabs.retain(|(p, _, _)| p != &path);
            }
            if self.closed_tabs.len() >= 16 {
                self.closed_tabs.remove(0);
            }
            self.closed_tabs.push((path, pos.line, pos.col));
        }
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
}
