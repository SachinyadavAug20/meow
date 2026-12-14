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
        KeyInput::Char('b') => Some(MoveDirection::WordBackward),
        KeyInput::Char('e') => Some(MoveDirection::WordEnd),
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
pub fn normal_operators(
    engine: &mut VimEngine,
    key: &KeyInput,
    count: usize,
) -> Option<Vec<EditorCommand>> {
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
        return Some(vec![cmd]);
    }

    let cmds = match key {
        KeyInput::Char('x') => {
            engine.operator = None;
            engine.count = None;
            (0..count).map(|_| EditorCommand::DeleteForward).collect()
        }
        KeyInput::Char('X') => {
            engine.operator = None;
            engine.count = None;
            (0..count).map(|_| EditorCommand::DeleteBackward).collect()
        }
        KeyInput::Char('d') => {
            if engine.operator == Some(Operator::Delete) {
                // dd - delete the current line.
                engine.operator = None;
                engine.count = None;
                vec![
                    EditorCommand::MoveCursor(MoveDirection::LineStart, 1),
                    EditorCommand::DeleteMotion(MoveDirection::LineEnd, 1),
                    // Include the newline: move down one char then delete it.
                    EditorCommand::MoveCursor(MoveDirection::Right, 1),
                    EditorCommand::DeleteForward,
                    EditorCommand::MoveCursor(MoveDirection::Down, count),
                ]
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
                // cc - change the current line.
                engine.operator = None;
                engine.count = None;
                vec![
                    EditorCommand::MoveCursor(MoveDirection::LineStart, 1),
                    EditorCommand::DeleteMotion(MoveDirection::LineEnd, 1),
                    EditorCommand::MoveCursor(MoveDirection::Right, 1),
                    EditorCommand::DeleteForward,
                    EditorCommand::SetMode(Mode::Insert),
                ]
            } else {
                engine.operator = Some(Operator::Change);
                Vec::new()
            }
        }
        KeyInput::Char('>') => {
            engine.operator = Some(Operator::Indent);
            Vec::new()
        }
        KeyInput::Char('<') => {
            engine.operator = Some(Operator::Outdent);
            Vec::new()
        }
        KeyInput::Char('p') => {
            engine.operator = None;
            engine.count = None;
            let (text, linewise) = engine.paste_register();
            let mut cmds: Vec<EditorCommand> = Vec::new();
            if linewise {
                // Paste on a new line below the current one.
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            }
            for _ in 0..count {
                cmds.push(EditorCommand::InsertText(text.clone()));
            }
            cmds
        }
        KeyInput::Char('P') => {
            engine.operator = None;
            engine.count = None;
            let (text, linewise) = engine.paste_register();
            let mut cmds: Vec<EditorCommand> = Vec::new();
            if linewise {
                // Paste on the current line (linewise paste before).
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            }
            for _ in 0..count {
                cmds.push(EditorCommand::InsertText(text.clone()));
            }
            cmds
        }
        KeyInput::Char('u') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::Undo]
        }
        KeyInput::Ctrl('r') => {
            engine.operator = None;
            engine.count = None;
            vec![EditorCommand::Redo]
        }
        KeyInput::Char('.') => {
            engine.operator = None;
            engine.count = None;
            if let Some(edit) = &engine.last_edit {
                return Some(vec![edit.clone()]);
            }
            Vec::new()
        }
        KeyInput::Char('r') => {
            engine.operator = None;
            engine.count = None;
            engine.pending = PendingKey::ReplaceChar;
            Vec::new()
        }
        _ => return None,
    };
    Some(cmds)
}
