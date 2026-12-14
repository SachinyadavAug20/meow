use meow_core::{EditorCommand, KeyInput};

use super::VimEngine;

/// Handle numeric count prefix accumulation (e.g. `3` in `3dw`).
///
/// Returns `Some(cmds)` when the key is a digit that extends the count,
/// `None` otherwise (so the caller can fall through to motion handling).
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
