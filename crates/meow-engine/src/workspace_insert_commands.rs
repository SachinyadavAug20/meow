//! Insert-mode command handlers for `EditorSession`.
//!
//! Extracted from `workspace_commands.rs` to stay under the 300 LOC cap.

use meow_core::EditorCommand;
use meow_core::Position;

use crate::session::EditorSession;

impl EditorSession {
    /// Handle insert-mode editor commands. Returns `None` for commands that
    /// are not insert-mode commands (to fall through to `Workspace::apply_command`).
    pub(crate) fn apply_insert_command(&mut self, cmd: &EditorCommand) -> Option<Position> {
        match cmd {
            EditorCommand::InsertNewline => {
                let buf = self.workspace.active_buffer_mut()?;
                let pos = buf.cursor_position();
                buf.insert_str(pos, "\n");
                Some(buf.cursor_position())
            }
            EditorCommand::InsertNewlineAutoIndent => {
                let buf = self.workspace.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let line = pos.line;
                // Copy the leading whitespace of the previous line.
                let indent = if line > 0 {
                    let prev_line = buf.line_str(line.saturating_sub(1)).unwrap_or_default();
                    prev_line
                        .chars()
                        .take_while(|c| c.is_whitespace())
                        .collect::<String>()
                } else {
                    String::new()
                };
                // Increase indent by one level (4 spaces) if the previous line
                // ends with an opener ({, (, [, or :).
                let indent = if line > 0
                    && buf
                        .line_str(line.saturating_sub(1))
                        .unwrap_or_default()
                        .trim_end()
                        .ends_with(['{', '(', '[', ':'])
                {
                    format!("{indent}    ")
                } else {
                    indent
                };
                buf.insert_str(pos, "\n");
                if !indent.is_empty() {
                    buf.insert_str(
                        Position {
                            line: line + 1,
                            col: 0,
                        },
                        &indent,
                    );
                }
                Some(buf.cursor_position())
            }
            EditorCommand::DeleteWordBackward => {
                // Delete the word before the cursor (Insert-mode Ctrl-w).
                let buf = self.workspace.active_buffer_mut()?;
                let pos = buf.cursor_position();
                if pos.col == 0 {
                    return Some(buf.cursor_position());
                }
                let line_str = buf.line_str(pos.line).unwrap_or_default();
                let chars: Vec<char> = line_str[..pos.col].chars().collect();
                // Find the start of the current word.
                let mut start = pos.col;
                while start > 0 {
                    let c = chars[start - 1];
                    if c.is_alphanumeric() || c == '_' {
                        start -= 1;
                    } else {
                        break;
                    }
                }
                // Delete from start to cursor.
                let char_start = buf.pos_to_char(meow_core::Position {
                    line: pos.line,
                    col: start,
                });
                let char_end = buf.pos_to_char_inclusive(meow_core::Position {
                    line: pos.line,
                    col: pos.col,
                });
                buf.delete_range(char_start, char_end);
                Some(buf.char_to_pos(char_start))
            }
            EditorCommand::DeleteToLineStart => {
                // Delete from cursor to start of line (Insert-mode Ctrl-u).
                let buf = self.workspace.active_buffer_mut()?;
                let pos = buf.cursor_position();
                if pos.col == 0 {
                    return Some(buf.cursor_position());
                }
                let char_start = buf.pos_to_char(meow_core::Position {
                    line: pos.line,
                    col: 0,
                });
                let char_end = buf.pos_to_char_inclusive(pos);
                buf.delete_range(char_start, char_end);
                Some(buf.char_to_pos(char_start))
            }
            EditorCommand::IndentLine => {
                // Indent the current line by one level (Insert-mode Ctrl-t).
                let buf = self.workspace.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let indent = "    ";
                buf.insert_str(
                    meow_core::Position {
                        line: pos.line,
                        col: 0,
                    },
                    indent,
                );
                Some(buf.cursor_position())
            }
            EditorCommand::DedentLine => {
                // Dedent the current line by one level (Insert-mode Ctrl-d).
                let buf = self.workspace.active_buffer_mut()?;
                let pos = buf.cursor_position();
                let line_str = buf.line_str(pos.line).unwrap_or_default();
                let leading_ws: String =
                    line_str.chars().take_while(|c| c.is_whitespace()).collect();
                let remove = leading_ws.len().min(4);
                if remove > 0 {
                    let char_start = buf.pos_to_char(meow_core::Position {
                        line: pos.line,
                        col: 0,
                    });
                    buf.delete_range(char_start, char_start + remove);
                }
                Some(buf.cursor_position())
            }
            _ => None,
        }
    }
}
