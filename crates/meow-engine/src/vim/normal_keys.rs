use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};

use super::{PendingKey, VimEngine};

/// Mode-switching and miscellaneous normal-mode keys.
///
/// Returns `Some(cmds)` when the key was handled, `None` otherwise (so the
/// caller can fall through to motion handling).
pub(crate) fn normal_misc_keys(
    engine: &mut VimEngine,
    key: &KeyInput,
) -> Option<Vec<EditorCommand>> {
    let mut cmds: Vec<EditorCommand> = Vec::new();
    match key {
        KeyInput::Esc | KeyInput::Ctrl('[') => {
            engine.operator = None;
            engine.count = None;
            // Clear search highlights (:noh) when pressing Esc in Normal mode.
            cmds.push(EditorCommand::ClearSearch);
        }
        KeyInput::Char('i') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Insert;
            cmds.push(EditorCommand::BeginUndoTransaction);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('a') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Insert;
            // Append after the cursor: `RightInclusive` may reach one past the
            // last character so text is inserted at end of line.
            cmds.push(EditorCommand::MoveCursor(MoveDirection::RightInclusive, 1));
            cmds.push(EditorCommand::BeginUndoTransaction);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('I') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Insert;
            // Insert at the first non-blank character of the line.
            cmds.push(EditorCommand::MoveCursor(MoveDirection::FirstNonBlank, 1));
            cmds.push(EditorCommand::BeginUndoTransaction);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('A') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Insert;
            // Append at end of line (inclusive end = one past last char).
            cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, 1));
            cmds.push(EditorCommand::BeginUndoTransaction);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('o') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Insert;
            engine.dot_begin();
            engine.dot_record_cmd(EditorCommand::OpenLineBelow);
            cmds.push(EditorCommand::BeginUndoTransaction);
            cmds.push(EditorCommand::OpenLineBelow);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('O') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Insert;
            engine.dot_begin();
            engine.dot_record_cmd(EditorCommand::OpenLineAbove);
            cmds.push(EditorCommand::BeginUndoTransaction);
            cmds.push(EditorCommand::OpenLineAbove);
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('v') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Visual;
            cmds.push(EditorCommand::SetMode(Mode::Visual));
        }
        KeyInput::Char('V') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::VisualLine;
            cmds.push(EditorCommand::SetMode(Mode::VisualLine));
        }
        KeyInput::Char(':') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Command;
            cmds.push(EditorCommand::SetMode(Mode::Command));
        }
        KeyInput::Char('/') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Search { forward: true };
            cmds.push(EditorCommand::SetMode(Mode::Search { forward: true }));
        }
        KeyInput::Char('?') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Search { forward: false };
            cmds.push(EditorCommand::SetMode(Mode::Search { forward: false }));
        }
        KeyInput::Char('n') => {
            engine.operator = None;
            engine.count = None;
            if let Some((_, forward)) = &engine.last_search {
                cmds.push(EditorCommand::FindNext { forward: *forward });
            }
        }
        KeyInput::Char('N') => {
            engine.operator = None;
            engine.count = None;
            if let Some((_, forward)) = &engine.last_search {
                cmds.push(EditorCommand::FindNext { forward: !*forward });
            }
        }
        KeyInput::Char('*') => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::SearchWord { forward: true });
        }
        KeyInput::Char('#') => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::SearchWord { forward: false });
        }
        KeyInput::Char('J') => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::JoinLines { add_space: true });
        }
        KeyInput::Char('K') => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::RequestHover);
        }
        KeyInput::Char('g') => {
            // `gJ` handled below via the pending `g` sequence; a bare `g`
            // starts `PendingKey::G` in `normal_motions`.
        }
        KeyInput::Ctrl('w') => {
            engine.operator = None;
            engine.count = None;
            // Window switching - simplified
        }
        KeyInput::Ctrl('a') => {
            engine.operator = None;
            engine.count = None;
            let count = engine.count.take().unwrap_or(1);
            cmds.push(EditorCommand::IncNumber { count });
        }
        KeyInput::Ctrl('x') => {
            engine.operator = None;
            engine.count = None;
            let count = engine.count.take().unwrap_or(1);
            cmds.push(EditorCommand::DecNumber { count });
        }
        KeyInput::Space => {
            engine.pending = PendingKey::Leader;
        }
        KeyInput::Char(';') => {
            engine.operator = None;
            engine.count = None;
            if let Some((forward, till, ch)) = engine.last_find {
                cmds.push(EditorCommand::FindChar {
                    forward,
                    till,
                    ch,
                    count: 1,
                });
            }
        }
        KeyInput::Char(',') => {
            engine.operator = None;
            engine.count = None;
            if let Some((forward, till, ch)) = engine.last_find {
                cmds.push(EditorCommand::FindChar {
                    forward: !forward,
                    till,
                    ch,
                    count: 1,
                });
            }
        }
        KeyInput::Char('s') => {
            // `s` / [count]s: delete char(s) under cursor and enter Insert.
            let count = engine.count.unwrap_or(1);
            engine.count = None;
            engine.dot_begin();
            for _ in 0..count {
                cmds.push(EditorCommand::DeleteChar { after: true });
                engine.dot_record_cmd(EditorCommand::DeleteChar { after: true });
            }
            engine.mode = Mode::Insert;
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('S') => {
            // `S`: clear line keeping indent, enter Insert at first non-blank
            // (same as `cc`).
            engine.operator = None;
            engine.count = None;
            engine.dot_begin();
            engine.dot_record_cmd(EditorCommand::ChangeLine);
            cmds.push(EditorCommand::ChangeLine);
            engine.mode = Mode::Insert;
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('C') => {
            // `C`: change to EOL = `c$`.
            engine.operator = None;
            engine.count = None;
            engine.dot_begin();
            engine.dot_record_cmd(EditorCommand::DeleteToEndOfLine);
            cmds.push(EditorCommand::DeleteToEndOfLine);
            engine.mode = Mode::Insert;
            cmds.push(EditorCommand::SetMode(Mode::Insert));
        }
        KeyInput::Char('D') => {
            // `D`: delete to EOL = `d$`.
            engine.operator = None;
            engine.count = None;
            engine.dot_begin();
            engine.dot_record_cmd(EditorCommand::DeleteToEndOfLine);
            engine.dot_end_normal();
            cmds.push(EditorCommand::DeleteToEndOfLine);
        }
        KeyInput::Char('Y') => {
            // `Y`: yank to EOL = `y$` (Neovim default since 0.6+).
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            cmds.push(EditorCommand::YankMotion(MoveDirection::LineEnd, 1));
        }
        KeyInput::Char('R') => {
            engine.operator = None;
            engine.count = None;
            engine.mode = Mode::Replace;
            cmds.push(EditorCommand::SetMode(Mode::Replace));
        }
        KeyInput::Char('q') => {
            engine.operator = None;
            engine.count = None;
            engine.pending = PendingKey::MacroRecord(' ');
            return Some(Vec::new());
        }
        KeyInput::Ctrl('f') => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::SetMode(meow_core::Mode::FileExplorer));
        }
        KeyInput::Ctrl('g') => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::SetMode(meow_core::Mode::LiveGrep));
        }
        KeyInput::Char('@') => {
            engine.operator = None;
            engine.count = None;
            engine.pending = PendingKey::MacroPlay;
            return Some(Vec::new());
        }
        KeyInput::F(1) => {
            engine.operator = None;
            engine.count = None;
            cmds.push(EditorCommand::Help);
        }
        KeyInput::Char('m') => {
            engine.operator = None;
            engine.count = None;
            engine.pending = PendingKey::MarkSet;
            return Some(Vec::new());
        }
        KeyInput::Char('`') | KeyInput::Char('\'') => {
            engine.operator = None;
            engine.count = None;
            engine.pending = PendingKey::MarkJump;
            return Some(Vec::new());
        }
        _ => {
            engine.operator = None;
            engine.count = None;
            return None;
        }
    }
    Some(cmds)
}
