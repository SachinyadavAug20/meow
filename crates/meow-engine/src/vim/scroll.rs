use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, ViewportScroll};

impl VimEngine {
    /// Handle viewport scroll keys (`Ctrl-e`, `Ctrl-y`, `Ctrl-d`, `Ctrl-u`,
    /// `Ctrl-f`, `Ctrl-b`, `PageUp`, `PageDown`, `H`, `M`, `L`).
    ///
    /// Returns `Some(cmds)` when the key was handled, `None` otherwise.
    pub(crate) fn scroll_motion(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let count = self.count.unwrap_or(1);
        self.count = None;
        let cmds = match key {
            KeyInput::Ctrl('e') => {
                vec![EditorCommand::ViewportScroll(
                    ViewportScroll::ScrollLinesDown(count),
                )]
            }
            KeyInput::Ctrl('y') => {
                vec![EditorCommand::ViewportScroll(
                    ViewportScroll::ScrollLinesUp(count),
                )]
            }
            KeyInput::Ctrl('d') => {
                vec![EditorCommand::ViewportScroll(ViewportScroll::HalfPageDown(
                    Some(count),
                ))]
            }
            KeyInput::Ctrl('u') => {
                vec![EditorCommand::ViewportScroll(ViewportScroll::HalfPageUp(
                    Some(count),
                ))]
            }
            KeyInput::Ctrl('f') | KeyInput::PageDown => {
                vec![EditorCommand::ViewportScroll(ViewportScroll::PageDown(
                    count,
                ))]
            }
            KeyInput::Ctrl('b') | KeyInput::PageUp => {
                vec![EditorCommand::ViewportScroll(ViewportScroll::PageUp(count))]
            }
            KeyInput::Char('H') => {
                vec![EditorCommand::ViewportScroll(
                    ViewportScroll::CursorToScreenTop(count),
                )]
            }
            KeyInput::Char('M') => {
                vec![EditorCommand::ViewportScroll(
                    ViewportScroll::CursorToScreenMiddle,
                )]
            }
            KeyInput::Char('L') => {
                vec![EditorCommand::ViewportScroll(
                    ViewportScroll::CursorToScreenBottom(count),
                )]
            }
            _ => return None,
        };
        Some(cmds)
    }
}
