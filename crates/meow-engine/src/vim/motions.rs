use meow_core::{EditorCommand, KeyInput, MoveDirection};

use super::VimEngine;

/// Handle pure cursor motions (`h/j/k/l`, `w/b/e`, `0/^/$`, `gg/G`, etc.).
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
            // Always enter PendingKey::G on the first g, preserving any count.
            // The second g (gg) resolves the jump in normal_pending.
            engine.pending = super::PendingKey::G;
            Vec::new()
        }
        KeyInput::Char('[') => {
            engine.pending = super::PendingKey::LBracket;
            Vec::new()
        }
        KeyInput::Char(']') => {
            engine.pending = super::PendingKey::RBracket;
            Vec::new()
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
        KeyInput::Char('{') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::ParagraphBackward,
                1,
            )]
        }
        KeyInput::Char('}') => {
            vec![EditorCommand::MoveCursor(
                MoveDirection::ParagraphForward,
                1,
            )]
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
