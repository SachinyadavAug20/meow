use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

use super::{Operator, PendingKey, VimEngine};

/// Returns the `MoveDirection` for a pure motion key, or `None` if the key is
/// not a motion (e.g. it starts a pending sequence like `g`).
pub(crate) fn motion_for_key(key: &KeyInput) -> Option<MoveDirection> {
    match key {
        KeyInput::Char('h') => Some(MoveDirection::Left),
        KeyInput::Char('j') => Some(MoveDirection::Down),
        KeyInput::Char('k') => Some(MoveDirection::Up),
        KeyInput::Char('l') => Some(MoveDirection::Right),
        KeyInput::Char('w') => Some(MoveDirection::WordForward),
        KeyInput::Char('W') => Some(MoveDirection::WordForwardBig),
        KeyInput::Char('b') => Some(MoveDirection::WordBackward),
        KeyInput::Char('B') => Some(MoveDirection::WordBackwardBig),
        KeyInput::Char('e') => Some(MoveDirection::WordEnd),
        KeyInput::Char('E') => Some(MoveDirection::WordEndBig),
        KeyInput::Char('$') => Some(MoveDirection::LineEnd),
        KeyInput::Char('0') => Some(MoveDirection::LineStart),
        KeyInput::Char('^') => Some(MoveDirection::LineStart),
        KeyInput::Char('G') => Some(MoveDirection::DocumentEnd),
        KeyInput::Up => Some(MoveDirection::Up),
        KeyInput::Down => Some(MoveDirection::Down),
        KeyInput::Left => Some(MoveDirection::Left),
        KeyInput::Right => Some(MoveDirection::Right),
        _ => None,
    }
}

/// Operator and mutation keys in normal mode. `count` is the accumulated
/// prefix. Returns `Some(cmds)` if the key was handled.
pub fn normal_operators(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    let count = engine.count.unwrap_or(1);
    // If we have a pending operator and this key is a motion, combine them
    // into a single operator+motion command (e.g. `dw`, `cw`, `y2l`, `dG`).
    if let Some(op) = engine.operator
        && let Some(dir) = motion_for_key(key)
    {
        engine.operator = None;
        engine.count = None;
        // Neovim treats `cw` like `ce` (change to end of current word).
        let dir = if matches!(op, Operator::Change) && matches!(key, KeyInput::Char('w')) {
            MoveDirection::WordEnd
        } else {
            dir
        };
        let cmd = match op {
            Operator::Delete => EditorCommand::DeleteMotion(dir, count),
            Operator::Yank => EditorCommand::YankMotion(dir, count),
            Operator::Change => EditorCommand::ChangeMotion(dir, count),
            _ => return None,
        };
        // Remember the last mutating command for `.` repeat.
        engine.last_edit = Some(cmd.clone());
        // Begin dot recording for change and delete operations so `.` can
        // replay them (e.g. `dw`, `dd`, `x`, `D`).
        if matches!(op, Operator::Change | Operator::Delete) {
            engine.dot_begin();
            engine.dot_record_cmd(cmd.clone());
            // Delete operations never enter Insert mode, so finalize
            // immediately; Change operations wait for `dot_end_insert`.
            if matches!(op, Operator::Delete) {
                engine.dot_end_normal();
            }
        }
        return Some(vec![cmd]);
    }

    let cmds = match key {
        KeyInput::Char('x') => {
            engine.operator = None;
            engine.count = None;
            let cmds: Vec<EditorCommand> = (0..count)
                .map(|_| EditorCommand::DeleteChar { after: true })
                .collect();
            engine.dot_begin();
            for cmd in &cmds {
                engine.dot_record_cmd(cmd.clone());
            }
            engine.dot_end_normal();
            cmds
        }
        KeyInput::Char('X') => {
            engine.operator = None;
            engine.count = None;
            let cmds: Vec<EditorCommand> = (0..count)
                .map(|_| EditorCommand::DeleteChar { after: false })
                .collect();
            engine.dot_begin();
            for cmd in &cmds {
                engine.dot_record_cmd(cmd.clone());
            }
            engine.dot_end_normal();
            cmds
        }
        KeyInput::Char('d') => {
            if engine.operator == Some(Operator::Delete) {
                // `dd` - delete the current line(s) (linewise).
                engine.operator = None;
                engine.count = None;
                let cmd = EditorCommand::DeleteLine { count };
                engine.last_edit = Some(cmd.clone());
                engine.dot_begin();
                engine.dot_record_cmd(cmd.clone());
                engine.dot_end_normal();
                vec![cmd]
            } else {
                engine.operator = Some(Operator::Delete);
                Vec::new()
            }
        }
        KeyInput::Char('y') => {
            if engine.operator == Some(Operator::Yank) {
                // yy - yank the current line into the register.
                engine.operator = None;
                engine.count = None;
                vec![
                    EditorCommand::MoveCursor(MoveDirection::LineStart, 1),
                    EditorCommand::YankMotion(MoveDirection::LineEnd, 1),
                ]
            } else {
                engine.operator = Some(Operator::Yank);
                Vec::new()
            }
        }
        KeyInput::Char('c') => {
            if engine.operator == Some(Operator::Change) {
                // cc - change the current line (linewise), preserving nothing;
                // enter Insert at the start of the (now empty) line.
                engine.operator = None;
                engine.count = None;
                let cmds = vec![
                    EditorCommand::BeginUndoTransaction,
                    EditorCommand::MoveCursor(MoveDirection::LineStart, 1),
                    EditorCommand::ChangeLine,
                    EditorCommand::SetMode(Mode::Insert),
                ];
                engine.dot_begin();
                for cmd in &cmds {
                    engine.dot_record_cmd(cmd.clone());
                }
                cmds
            } else {
                engine.operator = Some(Operator::Change);
                Vec::new()
            }
        }
        KeyInput::Char('s') => {
            engine.operator = None;
            engine.count = None;
            // Substitute char: delete char under cursor, yank it, enter Insert.
            vec![
                EditorCommand::DeleteChar { after: true },
                EditorCommand::SetMode(Mode::Insert),
            ]
        }
        KeyInput::Char('S') => {
            engine.operator = None;
            engine.count = None;
            vec![
                EditorCommand::ChangeLine,
                EditorCommand::SetMode(Mode::Insert),
            ]
        }
        KeyInput::Char('>') => {
            if engine.operator == Some(Operator::Indent) {
                // `>>`: indent the current line(s) linewise.
                engine.operator = None;
                engine.count = None;
                vec![EditorCommand::IndentMotion(MoveDirection::Down, count)]
            } else {
                engine.operator = Some(Operator::Indent);
                Vec::new()
            }
        }
        KeyInput::Char('<') => {
            if engine.operator == Some(Operator::Outdent) {
                // `<<`: outdent the current line(s) linewise.
                engine.operator = None;
                engine.count = None;
                vec![EditorCommand::OutdentMotion(MoveDirection::Down, count)]
            } else {
                engine.operator = Some(Operator::Outdent);
                Vec::new()
            }
        }
        KeyInput::Char('p') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::Put { after: true }]
        }
        KeyInput::Char('P') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::Put { after: false }]
        }
        KeyInput::Char('D') => {
            engine.operator = None;
            engine.count = None;
            // Delete to end of line.
            vec![EditorCommand::DeleteToEndOfLine]
        }
        KeyInput::Char('C') => {
            engine.operator = None;
            engine.count = None;
            // Change to end of line: delete to EOL, then enter Insert.
            vec![
                EditorCommand::DeleteToEndOfLine,
                EditorCommand::SetMode(Mode::Insert),
            ]
        }
        KeyInput::Char('u') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::Undo]
        }
        KeyInput::Char('U') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::LineUndo]
        }
        KeyInput::Ctrl('r') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::Redo]
        }
        KeyInput::Char('.') => {
            engine.operator = None;
            let count = engine.count.take();
            // Replay the last change inside one atomic undo transaction.
            return Some(engine.dot_repeat(count));
        }
        KeyInput::Char('r') => {
            engine.operator = None;
            engine.count = None;
            engine.pending = PendingKey::ReplaceChar;
            Vec::new()
        }
        KeyInput::Char('~') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::ToggleCase]
        }
        _ => return None,
    };
    Some(cmds)
}
