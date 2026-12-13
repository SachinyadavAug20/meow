use meow_core::{EditorCommand, KeyInput, MoveDirection};

use super::{PendingKey, VimEngine};

/// Handle a pending multi-key sequence in normal mode.
pub fn normal_pending(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    match engine.pending {
        PendingKey::G => {
            engine.pending = PendingKey::None;
            let cmds = match key {
                KeyInput::Char('g') => {
                    let count = engine.count.unwrap_or(1);
                    engine.count = None;
                    vec![EditorCommand::MoveCursor(
                        MoveDirection::DocumentStart,
                        count,
                    )]
                }
                KeyInput::Char(c) if c.is_ascii_digit() => {
                    let n = c.to_digit(10).unwrap() as usize;
                    engine.count = Some(engine.count.unwrap_or(0) * 10 + n);
                    engine.pending = PendingKey::G;
                    Vec::new()
                }
                _ => {
                    engine.pending = PendingKey::G;
                    Vec::new()
                }
            };
            return Some(cmds);
        }
        PendingKey::Find { .. } => {
            engine.pending = PendingKey::None;
            return Some(Vec::new());
        }
        PendingKey::ReplaceChar => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(ch) = key {
                return Some(vec![EditorCommand::InsertText(ch.to_string())]);
            }
            return Some(Vec::new());
        }
        PendingKey::TextObject { .. } => {
            engine.pending = PendingKey::None;
            return Some(Vec::new());
        }
        PendingKey::Leader => {
            engine.pending = PendingKey::None;
            return None; // handled by leader module
        }
        PendingKey::None => {}
    }
    None
}

/// Accumulate a numeric count prefix. Returns `Some(cmds)` if the key was
/// consumed as part of a count (no further processing), `None` otherwise.
pub fn normal_count(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    match key {
        KeyInput::Char(c) if c.is_ascii_digit() && *c != '0' => {
            let n = c.to_digit(10).unwrap() as usize;
            engine.count = Some(engine.count.unwrap_or(0) * 10 + n);
            Some(Vec::new())
        }
        KeyInput::Char('0') => {
            if engine.count.is_some() {
                let n = 0;
                engine.count = Some(engine.count.unwrap_or(0) * 10 + n);
                Some(Vec::new())
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Motion keys in normal mode. `count` is the already-accumulated prefix.
pub fn normal_motions(
    engine: &mut VimEngine,
    key: &KeyInput,
    count: usize,
) -> Option<Vec<EditorCommand>> {
    let cmds = match key {
        KeyInput::Char('h') => vec![EditorCommand::MoveCursor(MoveDirection::Left, count)],
        KeyInput::Char('j') => vec![EditorCommand::MoveCursor(MoveDirection::Down, count)],
        KeyInput::Char('k') => vec![EditorCommand::MoveCursor(MoveDirection::Up, count)],
        KeyInput::Char('l') => vec![EditorCommand::MoveCursor(MoveDirection::Right, count)],
        KeyInput::Char('w') => {
            vec![EditorCommand::MoveCursor(MoveDirection::WordForward, count)]
        }
        KeyInput::Char('b') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::WordBackward,
                count,
            )]
        }
        KeyInput::Char('$') => vec![EditorCommand::MoveCursor(MoveDirection::LineEnd, count)],
        KeyInput::Char('g') => {
            if engine.count.is_none() {
                engine.pending = PendingKey::G;
                Vec::new()
            } else {
                let count = engine.count.take().unwrap_or(1);
                vec![EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count,
                )]
            }
        }
        KeyInput::Char('G') => {
            vec![EditorCommand::MoveCursor(MoveDirection::DocumentEnd, count)]
        }
        KeyInput::Ctrl('d') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::HalfPageDown,
                count,
            )]
        }
        KeyInput::Ctrl('u') => {
            vec![EditorCommand::MoveCursor(MoveDirection::HalfPageUp, count)]
        }
        KeyInput::Ctrl('f') => {
            vec![EditorCommand::MoveCursor(MoveDirection::PageDown, count)]
        }
        KeyInput::Ctrl('b') => {
            vec![EditorCommand::MoveCursor(MoveDirection::PageUp, count)]
        }
        KeyInput::Enter => {
            vec![
                EditorCommand::MoveCursor(MoveDirection::Down, 1),
                EditorCommand::MoveCursor(MoveDirection::LineStart, 1),
            ]
        }
        KeyInput::Up | KeyInput::Down | KeyInput::Left | KeyInput::Right => {
            let dir = match key {
                KeyInput::Up => MoveDirection::Up,
                KeyInput::Down => MoveDirection::Down,
                KeyInput::Left => MoveDirection::Left,
                KeyInput::Right => MoveDirection::Right,
                _ => MoveDirection::Down,
            };
            vec![EditorCommand::MoveCursor(dir, count)]
        }
        _ => return None,
    };
    Some(cmds)
}
