//! Editing operations: copy/cut, word selection, line move/duplicate, and
//! global editing key chord handling.
use gpui::{ClipboardItem, Context, Keystroke, Window};
use meow_core::{KeyInput, Mode};

use crate::view::EditorView;

/// Sync vertical/horizontal scroll to the active buffer's cursor position.
pub(crate) fn sync_cursor_view(view: &mut EditorView, window: &mut Window) {
    if let Some(buf) = view.session.workspace.active_buffer() {
        let pos = buf.cursor_position();
        view.sync_scroll(pos.line);
        let canvas_w = window.bounds().size.width.to_f64() as f32 - view.canvas_origin_x;
        view.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
    }
}

impl EditorView {
    /// Handle editing-related key chords (Ctrl+Z/C/X/A/D, Alt+Up/Down,
    /// Shift+Alt+Down) before Vim engine dispatch. Returns `true` if the key
    /// was consumed.
    pub(crate) fn handle_editing_keys(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;

        if ctrl {
            match keystroke.key.as_str() {
                "z" => {
                    // Ctrl+Z -> undo.
                    self.session.handle_key(KeyInput::Ctrl('z'));
                    return true;
                }
                "Z" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+Z -> redo.
                    self.session.handle_key(KeyInput::Ctrl('r'));
                    return true;
                }
                "c" => {
                    // Ctrl+C -> copy selection (Normal/Visual).
                    if matches!(
                        self.session.vim.mode,
                        Mode::Normal | Mode::Visual | Mode::VisualLine
                    ) {
                        self.copy_selection(cx);
                    }
                    return true;
                }
                "x" => {
                    // Ctrl+X -> cut selection (Normal/Visual).
                    if matches!(
                        self.session.vim.mode,
                        Mode::Normal | Mode::Visual | Mode::VisualLine
                    ) {
                        self.cut_selection(cx);
                    }
                    return true;
                }
                "a" => {
                    // Ctrl+A -> select all (Normal mode).
                    if matches!(self.session.vim.mode, Mode::Normal) {
                        self.select_all(cx);
                    }
                    return true;
                }
                "o" => {
                    // Ctrl+O -> jump back through the LSP jumplist (Normal mode).
                    if matches!(self.session.vim.mode, Mode::Normal)
                        && let Some(entry) = self.session.lsp_state.jumplist.jump_back()
                    {
                        self.open_file_at(entry.path, entry.line, entry.col, cx);
                    }
                    return true;
                }
                "i" => {
                    // Ctrl+I -> jump forward through the LSP jumplist (Normal mode).
                    if matches!(self.session.vim.mode, Mode::Normal)
                        && let Some(entry) = self.session.lsp_state.jumplist.jump_forward()
                    {
                        self.open_file_at(entry.path, entry.line, entry.col, cx);
                    }
                    return true;
                }
                "d" => {
                    // Ctrl+D -> select word / add cursor.
                    self.select_word_or_add_cursor(cx);
                    return true;
                }
                _ => {}
            }
        }

        // Alt+Up / Alt+Down -> move line up/down.
        if keystroke.modifiers.alt && !ctrl {
            match keystroke.key.as_str() {
                "up" => {
                    self.move_line_up(cx);
                    return true;
                }
                "down" => {
                    if keystroke.modifiers.shift {
                        self.duplicate_line(cx);
                    } else {
                        self.move_line_down(cx);
                    }
                    return true;
                }
                _ => {}
            }
        }

        false
    }
}

impl EditorView {
    /// Copy the current selection to the OS clipboard (Ctrl+C).
    pub(crate) fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let text = self.selected_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        cx.notify();
    }

    /// Cut the current selection to the OS clipboard (Ctrl+X).
    pub(crate) fn cut_selection(&mut self, cx: &mut Context<Self>) {
        let text = self.selected_text();
        if text.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        let anchor = self.session.selection.anchor;
        let head = self.session.selection.head;
        let (start, end) = if anchor < head {
            (anchor, head)
        } else {
            (head, anchor)
        };
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let start_char = buf.pos_to_char(start);
        let end_char = buf.pos_to_char_inclusive(end);
        buf.delete_range(start_char, end_char);
        buf.set_cursor_position(start);
        self.session.selection = meow_core::Selection::caret(start);
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    /// Return the text of the current selection, or empty string if none.
    fn selected_text(&self) -> String {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return String::new();
        };
        let anchor = self.session.selection.anchor;
        let head = self.session.selection.head;
        if anchor == head {
            return String::new();
        }
        let (start, end) = if anchor < head {
            (anchor, head)
        } else {
            (head, anchor)
        };
        buf.text_between(start, end)
    }

    /// Select the word under the cursor (Ctrl+D). Enters Visual mode.
    pub(crate) fn select_word_or_add_cursor(&mut self, cx: &mut Context<Self>) {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return;
        };
        let pos = buf.cursor_position();
        let line_str = buf.line_str(pos.line).unwrap_or_default();
        let chars: Vec<char> = line_str.chars().collect();
        if pos.col >= chars.len() {
            return;
        }
        let c = chars[pos.col];
        if !c.is_alphanumeric() && c != '_' {
            return;
        }
        let mut start = pos.col;
        while start > 0
            && (chars[start.saturating_sub(1)].is_alphanumeric()
                || chars[start.saturating_sub(1)] == '_')
        {
            start -= 1;
        }
        let mut end = pos.col;
        while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
            end += 1;
        }
        self.session.selection = meow_core::Selection::new(
            meow_core::Position {
                line: pos.line,
                col: start,
            },
            meow_core::Position {
                line: pos.line,
                col: end,
            },
        );
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(meow_core::Position {
                line: pos.line,
                col: end,
            });
        }
        self.session.vim.mode = Mode::Visual;
        cx.notify();
    }

    /// Move the current line up by one (Alt+Up).
    pub(crate) fn move_line_up(&mut self, cx: &mut Context<Self>) {
        self.move_line(cx, -1);
    }

    /// Move the current line down by one (Alt+Down).
    pub(crate) fn move_line_down(&mut self, cx: &mut Context<Self>) {
        self.move_line(cx, 1);
    }

    /// Move the current line by `delta` lines (-1 or +1).
    fn move_line(&mut self, cx: &mut Context<Self>, delta: isize) {
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let line = buf.cursor_position().line as isize;
        let target = (line + delta).clamp(0, buf.line_count().saturating_sub(1) as isize) as usize;
        if target == line as usize {
            return;
        }
        let line_len = buf.line_len(line as usize).unwrap_or(0);
        let start_char = buf.pos_to_char(meow_core::Position {
            line: line as usize,
            col: 0,
        });
        let end_char = buf.pos_to_char_inclusive(meow_core::Position {
            line: line as usize,
            col: line_len,
        });
        let removed: String = buf
            .rope
            .get_slice(start_char..end_char)
            .map_or(String::new(), |s| s.to_string());
        buf.rope.remove(start_char..end_char);
        let insert_at = if delta < 0 {
            buf.pos_to_char(meow_core::Position {
                line: target,
                col: 0,
            })
        } else {
            buf.pos_to_char_inclusive(meow_core::Position {
                line: target,
                col: buf.line_len(target).unwrap_or(0),
            })
        };
        buf.rope.insert(insert_at, &removed);
        buf.dirty = true;
        buf.revision += 1;
        buf.set_cursor_position(meow_core::Position {
            line: target,
            col: 0,
        });
        cx.notify();
    }

    /// Duplicate the current line down (Shift+Alt+Down).
    pub(crate) fn duplicate_line(&mut self, cx: &mut Context<Self>) {
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let line = buf.cursor_position().line;
        let line_len = buf.line_len(line).unwrap_or(0);
        let start_char = buf.pos_to_char(meow_core::Position { line, col: 0 });
        let end_char = buf.pos_to_char_inclusive(meow_core::Position {
            line,
            col: line_len,
        });
        let removed: String = buf
            .rope
            .get_slice(start_char..end_char)
            .map_or(String::new(), |s| s.to_string());
        let insert_at = buf.pos_to_char_inclusive(meow_core::Position {
            line,
            col: line_len,
        });
        buf.rope.insert(insert_at, &format!("\n{}", removed));
        buf.dirty = true;
        buf.revision += 1;
        buf.set_cursor_position(meow_core::Position {
            line: line + 1,
            col: 0,
        });
        cx.notify();
    }
}
