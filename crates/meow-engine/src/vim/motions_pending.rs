use meow_core::{EditorCommand, KeyInput, MoveDirection};

use super::{Operator, PendingKey, VimEngine};
use crate::vim::operators::motion_for_key;

/// Handle pending multi-key sequences (after `g`, `gc`, `"`, `r`, `i`/`a`, `f`/`F`/`t`/`T`, `m`, `` ` ``/`'`, `q`, `@`).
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
                    engine.count = None;
                    return Some(vec![EditorCommand::ToggleComment]);
                }
                _ => {
                    if motion_for_key(key).is_some() {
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
            return None;
        }
        PendingKey::LeaderF => {
            return None;
        }
        PendingKey::LeaderB => {
            return None;
        }
        PendingKey::LeaderT => {
            return None;
        }
        PendingKey::None => {}
    }
    None
}
