use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

use super::{Operator, PendingKey, VimEngine};

/// Operator and mutation keys in normal mode. `count` is the accumulated
/// prefix. Returns `Some(cmds)` if the key was handled.
pub fn normal_operators(
    engine: &mut VimEngine,
    key: &KeyInput,
    count: usize,
) -> Option<Vec<EditorCommand>> {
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
                // dd - delete line
                engine.operator = None;
                engine.count = None;
                vec![
                    EditorCommand::DeleteSelection,
                    EditorCommand::MoveCursor(MoveDirection::Down, count),
                ]
            } else {
                engine.operator = Some(Operator::Delete);
                Vec::new()
            }
        }
        KeyInput::Char('y') => {
            if engine.operator == Some(Operator::Yank) {
                // yy - yank line
                engine.operator = None;
                engine.count = None;
                vec![EditorCommand::SetMode(Mode::Normal)]
            } else {
                engine.operator = Some(Operator::Yank);
                Vec::new()
            }
        }
        KeyInput::Char('c') => {
            if engine.operator == Some(Operator::Change) {
                // cc - change line
                engine.operator = None;
                engine.count = None;
                vec![
                    EditorCommand::DeleteSelection,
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
            (0..count)
                .map(|_| EditorCommand::InsertText(engine.register.text.clone()))
                .collect()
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
                let cmds = Vec::new();
                for key_str in edit {
                    let _ = key_str;
                }
                cmds
            } else {
                Vec::new()
            }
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
