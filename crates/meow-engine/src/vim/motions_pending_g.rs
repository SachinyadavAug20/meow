//! `g`-prefix motions (e.g. `gg`, `ge`, `gj`, `gc`).
//!
//! Extracted from `motions_pending.rs` to keep that module under the file-size
//! cap.

use super::{Operator, PendingKey, VimEngine};
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection, Position, Selection};

/// Handle the second key of a `g`-prefixed pending sequence (`gg`, `ge`,
/// `gj`, `gc`, `gd`, `gt`, `g/`, digits, ...).
pub(crate) fn g_pending(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    engine.pending = PendingKey::None;
    let cmds = match key {
        KeyInput::Char('g') => {
            let count = engine.count.take().unwrap_or(1);
            if let Some(op) = engine.operator.take() {
                let cmd = match op {
                    Operator::Delete => {
                        EditorCommand::DeleteMotion(MoveDirection::DocumentStart, count)
                    }
                    Operator::Change => {
                        EditorCommand::ChangeMotion(MoveDirection::DocumentStart, count)
                    }
                    Operator::Yank => {
                        EditorCommand::YankMotion(MoveDirection::DocumentStart, count)
                    }
                    _ => return Some(Vec::new()),
                };
                engine.last_edit = Some(cmd.clone());
                return Some(vec![cmd]);
            }
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(MoveDirection::DocumentStart, 1));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, count - 1));
            } else {
                cmds.push(EditorCommand::MoveCursor(MoveDirection::DocumentStart, 1));
            }
            cmds
        }
        KeyInput::Char('e') => {
            let count = engine.count.take().unwrap_or(1);
            vec![EditorCommand::MoveCursor(
                MoveDirection::WordBackward,
                count,
            )]
        }
        KeyInput::Char('E') => {
            let count = engine.count.take().unwrap_or(1);
            vec![EditorCommand::MoveCursor(
                MoveDirection::WordBackwardBig,
                count,
            )]
        }
        KeyInput::Char('j') => {
            engine.count = None;
            vec![EditorCommand::MoveCursor(MoveDirection::Down, 1)]
        }
        KeyInput::Char('k') => {
            engine.count = None;
            vec![EditorCommand::MoveCursor(MoveDirection::Up, 1)]
        }
        KeyInput::Char('0') => {
            engine.count = None;
            vec![EditorCommand::MoveCursor(MoveDirection::LineStart, 1)]
        }
        KeyInput::Char('^') => {
            engine.count = None;
            vec![EditorCommand::MoveCursor(MoveDirection::FirstNonBlank, 1)]
        }
        KeyInput::Char('$') => {
            engine.count = None;
            vec![EditorCommand::MoveCursor(MoveDirection::LineEnd, 1)]
        }
        KeyInput::Char('v') => {
            engine.count = None;
            if let Some((start, end)) = engine.visual_range {
                vec![
                    EditorCommand::SetMode(Mode::Visual),
                    EditorCommand::MoveCursorTo(Position {
                        line: start,
                        col: 0,
                    }),
                    EditorCommand::SetSelection(Selection::new(
                        Position {
                            line: start,
                            col: 0,
                        },
                        Position { line: end, col: 0 },
                    )),
                ]
            } else {
                Vec::new()
            }
        }
        KeyInput::Char('i') => {
            engine.count = None;
            vec![EditorCommand::SetMode(Mode::Insert)]
        }
        KeyInput::Char('c') => {
            engine.pending = PendingKey::Comment;
            Vec::new()
        }
        KeyInput::Char('d') => {
            engine.count = None;
            vec![EditorCommand::GotoDefinition]
        }
        KeyInput::Char('r') => {
            // `grn` → rename symbol under cursor.
            engine.pending = PendingKey::Gr;
            Vec::new()
        }
        KeyInput::Char('J') => {
            engine.count = None;
            vec![EditorCommand::JoinLines { add_space: false }]
        }
        KeyInput::Char('_') => {
            engine.count = None;
            vec![EditorCommand::MoveCursor(MoveDirection::LastNonBlank, 1)]
        }
        KeyInput::Char('t') => {
            engine.count = None;
            vec![EditorCommand::NextBuffer]
        }
        KeyInput::Char('T') => {
            engine.count = None;
            vec![EditorCommand::PrevBuffer]
        }
        KeyInput::Char(c) if c.is_ascii_digit() => {
            let n = c.to_digit(10).unwrap() as usize;
            engine.count = Some(engine.count.unwrap_or(0) * 10 + n);
            engine.pending = PendingKey::G;
            Vec::new()
        }
        KeyInput::Ctrl('g') => {
            engine.count = None;
            engine.pending = PendingKey::None;
            vec![EditorCommand::FileInfo]
        }
        _ => {
            engine.count = None;
            engine.operator = None;
            Vec::new()
        }
    };
    Some(cmds)
}
