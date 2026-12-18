//! Handling for pending `z` viewport scroll commands (`zz`, `zt`, `zb`,
//! `z<CR>`, `z.`, `z-`) and `Z` save/quit commands (`ZZ`, `ZQ`).
//!
//! Kept separate from `motions_pending.rs` to stay under the 300 LOC cap.

use meow_core::{EditorCommand, KeyInput, MoveDirection, ViewportScroll};

use super::{PendingKey, VimEngine};

/// Resolve a pending `z` key sequence (Normal/Visual/Operator-Pending mode).
///
/// Returns `Some(cmds)` when the sequence completed, `None` when more keys are
/// expected (e.g. a digit for a count).
pub(crate) fn pending_z(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    engine.pending = PendingKey::None;
    let count = engine.count.take().unwrap_or(1);

    match key {
        KeyInput::Char('z') => {
            // zz: center cursor line.
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count - 1,
                ));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
            }
            cmds.push(EditorCommand::ViewportScroll(ViewportScroll::CenterCursor));
            Some(cmds)
        }
        KeyInput::Char('t') => {
            // zt: scroll cursor line to top.
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count - 1,
                ));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
            }
            cmds.push(EditorCommand::ViewportScroll(ViewportScroll::TopCursor));
            Some(cmds)
        }
        KeyInput::Char('b') => {
            // zb: scroll cursor line to bottom.
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count - 1,
                ));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
            }
            cmds.push(EditorCommand::ViewportScroll(ViewportScroll::BottomCursor));
            Some(cmds)
        }
        KeyInput::Enter => {
            // z<CR>: scroll to top + first non-blank.
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count - 1,
                ));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
            }
            cmds.push(EditorCommand::ViewportScroll(
                ViewportScroll::TopCursorFirstNonBlank,
            ));
            Some(cmds)
        }
        KeyInput::Char('.') => {
            // z.: center + first non-blank.
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count - 1,
                ));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
            }
            cmds.push(EditorCommand::ViewportScroll(
                ViewportScroll::CenterCursorFirstNonBlank,
            ));
            Some(cmds)
        }
        KeyInput::Char('-') => {
            // z-: bottom + first non-blank.
            let mut cmds = Vec::new();
            if count > 1 {
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::DocumentStart,
                    count - 1,
                ));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
            }
            cmds.push(EditorCommand::ViewportScroll(
                ViewportScroll::BottomCursorFirstNonBlank,
            ));
            Some(cmds)
        }
        _ => {
            // Unknown key after z: reset cleanly, do nothing.
            None
        }
    }
}

/// Resolve a pending `Z` key sequence (Normal mode only).
///
/// `ZZ` -> save + quit. `ZQ` -> force quit. Any other key resets to None.
pub(crate) fn pending_big_z(engine: &mut VimEngine, key: &KeyInput) -> Option<Vec<EditorCommand>> {
    engine.pending = PendingKey::None;
    engine.count = None;
    match key {
        KeyInput::Char('Z') => {
            // ZZ: save current buffer if modified and quit.
            Some(vec![
                EditorCommand::SaveBuffer,
                EditorCommand::Quit { force: false },
            ])
        }
        KeyInput::Char('Q') => {
            // ZQ: force quit without saving.
            Some(vec![EditorCommand::Quit { force: true }])
        }
        _ => {
            // Unknown key after Z: reset cleanly, do nothing.
            None
        }
    }
}
