use meow_core::{EditorCommand, KeyInput, MoveDirection};

use super::{Operator, PendingKey, VimEngine};
use crate::vim::operators::motion_for_key;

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
                KeyInput::Char('c') => {
                    // `gc` - comment operator, awaits a motion (or `c` for `gcc`).
                    engine.pending = PendingKey::Comment;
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
        PendingKey::Comment => {
            engine.pending = PendingKey::None;
            match key {
                KeyInput::Char('c') => {
                    // `gcc` - toggle comment on the current line.
                    engine.count = None;
                    return Some(vec![EditorCommand::ToggleComment]);
                }
                _ => {
                    // `gc<motion>` - toggle comment over the motion range.
                    #[allow(clippy::needless_borrow)]
                    if motion_for_key(&key).is_some() {
                        engine.count = None;
                        return Some(vec![EditorCommand::ToggleComment]);
                    }
                    return Some(Vec::new());
                }
            }
        }
        PendingKey::MacroRecord(_) => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(c) = key {
                engine.recording_macro = Some(*c);
                engine.macro_buffer.clear();
            }
            return Some(Vec::new());
        }
        PendingKey::MacroPlay => {
            engine.pending = PendingKey::None;
            let reg = match key {
                KeyInput::Char('@') => engine.last_macro.unwrap_or(' '),
                KeyInput::Char(c) => *c,
                _ => return Some(Vec::new()),
            };
            return Some(engine.macro_replay(reg));
        }
        PendingKey::MarkSet => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(c) = key {
                return Some(vec![EditorCommand::SetMark(*c)]);
            }
            return Some(Vec::new());
        }
        PendingKey::MarkJump => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(c) = key {
                return Some(vec![EditorCommand::JumpToMark(*c)]);
            }
            return Some(Vec::new());
        }
        PendingKey::Find {
            forward,
            till,
            operator,
        } => {
            engine.pending = PendingKey::None;
            let ch = match key {
                KeyInput::Char(c) => *c,
                _ => return Some(Vec::new()),
            };
            let count = engine.count.take().unwrap_or(1);
            engine.last_find = Some((forward, till, ch));
            match operator {
                Some(op) => {
                    let op_char = match op {
                        Operator::Delete => 'd',
                        Operator::Change => 'c',
                        Operator::Yank => 'y',
                        _ => 'd',
                    };
                    return Some(vec![EditorCommand::FindOp {
                        operator: op_char,
                        forward,
                        till,
                        ch,
                        count,
                    }]);
                }
                None => {
                    return Some(vec![EditorCommand::FindChar {
                        forward,
                        till,
                        ch,
                        count,
                    }]);
                }
            }
        }
        PendingKey::ReplaceChar => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(ch) = key {
                return Some(vec![EditorCommand::ReplaceChar(*ch)]);
            }
            return Some(Vec::new());
        }
        PendingKey::TextObject { inner } => {
            engine.pending = PendingKey::None;
            let target = match key {
                KeyInput::Char(c) => *c,
                _ => return Some(Vec::new()),
            };
            let op = engine.operator.take();
            engine.count = None;
            let op_char = match op {
                Some(super::Operator::Delete) => 'd',
                Some(super::Operator::Change) => 'c',
                Some(super::Operator::Yank) => 'y',
                Some(super::Operator::Indent) => '>',
                Some(super::Operator::Outdent) => '<',
                None => 'd',
            };
            let cmd = EditorCommand::TextObject {
                operator: op_char,
                inner,
                target,
            };
            // Remember the last mutating command for `.` repeat.
            engine.last_edit = Some(cmd.clone());
            return Some(vec![cmd]);
        }
        PendingKey::Register => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(c) = key {
                engine.pending_register = Some(*c);
            }
            return Some(Vec::new());
        }
        PendingKey::Leader => {
            return None; // handled by leader module
        }
        PendingKey::LeaderF => {
            return None; // handled by leader module (leader_f_key)
        }
        PendingKey::None => {}
    }
    None
}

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

pub fn normal_motions(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    let count = engine.count.unwrap_or(1);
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
        KeyInput::Char('0') => {
            vec![EditorCommand::MoveCursor(MoveDirection::LineStart, count)]
        }
        KeyInput::Char('^') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::FirstNonBlank,
                count,
            )]
        }
        KeyInput::Char('e') => {
            vec![EditorCommand::MoveCursor(MoveDirection::WordEnd, count)]
        }
        KeyInput::Char('E') => {
            vec![EditorCommand::MoveCursor(MoveDirection::WordEndBig, count)]
        }
        KeyInput::Char('W') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::WordForwardBig,
                count,
            )]
        }
        KeyInput::Char('B') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::WordBackwardBig,
                count,
            )]
        }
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
        KeyInput::Char('%') => {
            vec![EditorCommand::MatchBracket]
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
    engine.count = None;
    Some(cmds)
}
