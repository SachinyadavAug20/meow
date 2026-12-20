use super::{Operator, PendingKey, VimEngine};
use crate::vim::operators::motion_for_key;
use crate::vim::scroll_z::{pending_big_z, pending_z};
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection, Position, Selection};
pub fn normal_pending(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    match engine.pending {
        PendingKey::G => {
            engine.pending = PendingKey::None;
            let cmds = match key {
                KeyInput::Char('g') => {
                    let count = engine.count.take().unwrap_or(1);
                    engine.count = None;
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
            return Some(cmds);
        }
        PendingKey::RBracket => {
            engine.pending = PendingKey::None;
            let cmds = match key {
                KeyInput::Char('d') => {
                    engine.count = None;
                    vec![EditorCommand::NextDiagnostic]
                }
                _ => {
                    engine.count = None;
                    engine.operator = None;
                    Vec::new()
                }
            };
            return Some(cmds);
        }
        PendingKey::LBracket => {
            engine.pending = PendingKey::None;
            let cmds = match key {
                KeyInput::Char('d') => {
                    engine.count = None;
                    vec![EditorCommand::PrevDiagnostic]
                }
                _ => {
                    engine.count = None;
                    engine.operator = None;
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
            if matches!(
                op,
                Some(super::Operator::Change) | Some(super::Operator::Delete)
            ) {
                engine.dot_begin();
                engine.dot_record_cmd(cmd.clone());
                if matches!(op, Some(super::Operator::Delete)) {
                    engine.dot_end_normal();
                }
            }
            return Some(vec![cmd]);
        }
        PendingKey::Register => {
            engine.pending = PendingKey::None;
            if let KeyInput::Char(c) = key {
                engine.pending_register = Some(*c);
            }
            return Some(Vec::new());
        }
        PendingKey::Leader | PendingKey::LeaderF | PendingKey::LeaderB | PendingKey::LeaderT => {
            return None;
        }
        PendingKey::Z => return pending_z(engine, key),
        PendingKey::BigZ => return pending_big_z(engine, key),
        PendingKey::None => {}
    }
    None
}
