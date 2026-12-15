//! Insert-mode auto-pairs handling for EditorSession.
//!
//! Kept separate from `session.rs` to stay under the 300 LOC cap.

use crate::session::EditorSession;
use meow_core::{EditorCommand, KeyInput};

impl EditorSession {
    /// Handle auto-pairs for Insert mode. Returns `Some(commands)` when the
    /// key triggers auto-pair behavior, otherwise `None` to fall through to
    /// normal insert handling.
    ///
    /// Rules:
    /// - Opening char `(`, `[`, `{`, `"`, `'`: insert matching pair when the
    ///   next char is whitespace, a closing delimiter, or EOL.
    /// - Closing char `)`, `]`, `}`, `"`, `'`: skip over if cursor sits right
    ///   before that same closing char.
    /// - Backspace: delete both chars of an empty pair `(|)`, `[|]`, `{|}`,
    ///   `"|"`, `'|'` atomically.
    pub(crate) fn handle_insert_autopairs(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let buf = self.workspace.active_buffer_mut()?;
        let pos = buf.cursor_position();
        let line = pos.line;
        let col = pos.col;
        let line_str = buf.line_str(line).unwrap_or_default();
        let next_char = line_str.chars().nth(col);

        let is_whitespace_or_closing_or_eol = matches!(
            next_char,
            None | Some(' ')
                | Some('\t')
                | Some(')')
                | Some(']')
                | Some('}')
                | Some('"')
                | Some('\'')
        );

        match key {
            // --- Opening chars: insert pair ---
            KeyInput::Char('(') if is_whitespace_or_closing_or_eol => {
                Some(vec![EditorCommand::InsertText("()".to_string())])
            }
            KeyInput::Char('[') if is_whitespace_or_closing_or_eol => {
                Some(vec![EditorCommand::InsertText("[]".to_string())])
            }
            KeyInput::Char('{') if is_whitespace_or_closing_or_eol => {
                Some(vec![EditorCommand::InsertText("{}".to_string())])
            }
            KeyInput::Char('"') if is_whitespace_or_closing_or_eol => {
                Some(vec![EditorCommand::InsertText("\"\"".to_string())])
            }
            KeyInput::Char('\'') if is_whitespace_or_closing_or_eol => {
                Some(vec![EditorCommand::InsertText("''".to_string())])
            }

            // --- Closing chars: skip over if already there ---
            KeyInput::Char(')') if next_char == Some(')') => Some(vec![EditorCommand::MoveCursor(
                meow_core::MoveDirection::Right,
                1,
            )]),
            KeyInput::Char(']') if next_char == Some(']') => Some(vec![EditorCommand::MoveCursor(
                meow_core::MoveDirection::Right,
                1,
            )]),
            KeyInput::Char('}') if next_char == Some('}') => Some(vec![EditorCommand::MoveCursor(
                meow_core::MoveDirection::Right,
                1,
            )]),
            KeyInput::Char('"') if next_char == Some('"') => Some(vec![EditorCommand::MoveCursor(
                meow_core::MoveDirection::Right,
                1,
            )]),
            KeyInput::Char('\'') if next_char == Some('\'') => {
                Some(vec![EditorCommand::MoveCursor(
                    meow_core::MoveDirection::Right,
                    1,
                )])
            }

            // --- Backspace: delete empty pair atomically ---
            KeyInput::Backspace => {
                let prev_char = line_str.chars().nth(col.saturating_sub(1));
                let is_empty_pair = matches!(
                    (prev_char, next_char),
                    (Some('('), Some(')'))
                        | (Some('['), Some(']'))
                        | (Some('{'), Some('}'))
                        | (Some('"'), Some('"'))
                        | (Some('\''), Some('\''))
                );
                if is_empty_pair {
                    // DeleteBackward removes the opening char; DeleteForward
                    // removes the closing char now under the cursor.
                    Some(vec![
                        EditorCommand::DeleteBackward,
                        EditorCommand::DeleteForward,
                    ])
                } else {
                    None
                }
            }

            _ => None,
        }
    }
}
