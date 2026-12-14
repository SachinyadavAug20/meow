use crate::Position;
use std::path::PathBuf;

/// Commands that can be dispatched to the editor engine, either from the UI
/// or from the Vim keybinding engine.
#[derive(Debug, Clone)]
pub enum EditorCommand {
    /// Insert text at the current cursor.
    InsertText(String),
    /// Insert a newline at the current cursor.
    InsertNewline,
    /// Delete the character before the cursor (backspace).
    DeleteBackward,
    /// Delete the character under the cursor (forward delete).
    DeleteForward,
    /// Delete from cursor to end of line.
    DeleteToEndOfLine,
    /// Delete the current selection.
    DeleteSelection,
    /// Move the cursor.
    MoveCursor(MoveDirection, usize),
    /// Move the cursor to an absolute position (used by the jump list).
    MoveCursorTo(Position),
    /// Operator applied to a text object (e.g. `di"`, `ci{`, `yiw`).
    /// `operator` is one of `d`, `c`, `y`, `>`, `<`.
    TextObject {
        operator: char,
        inner: bool,
        target: char,
    },
    /// Move the cursor to the next/previous occurrence of `ch` on the current line.
    /// `forward` = `f`/`t`, `till` = stop *before* the char (`t`/`T`).
    FindChar {
        forward: bool,
        till: bool,
        ch: char,
        count: usize,
    },
    /// Toggle the line comment on the current line (`gcc`).
    ToggleComment,
    /// Increment the number under/after the cursor (`Ctrl-a`).
    IncNumber { count: usize },
    /// Decrement the number under/after the cursor (`Ctrl-x`).
    DecNumber { count: usize },
    /// Jump to the next/previous match of the last search pattern.
    FindNext { forward: bool },
    /// Search for the word under the cursor, then jump to the next match.
    SearchWord { forward: bool },
    /// Clear the last search pattern and its highlights (`:noh`).
    ClearSearch,
    /// Set a mark (`m<a-z>`).
    SetMark(char),
    /// Jump to a mark (`` `<a-z> ``).
    JumpToMark(char),
    /// Substitute `:s/old/new/` / `:%s/old/new/g`. `whole_buffer` = `%` range,
    /// `global` = replace all occurrences on the line(s).
    Substitute {
        pattern: String,
        replacement: String,
        global: bool,
        whole_buffer: bool,
    },
    /// Set the selection directly.
    SetSelection(crate::Selection),
    /// Change editor mode.
    SetMode(crate::Mode),
    /// Save the active buffer.
    SaveBuffer,
    /// Save the active buffer to a specific path.
    SaveBufferAs(PathBuf),
    /// Open a file in a new buffer tab.
    OpenFile(PathBuf),
    /// Close the current buffer tab.
    CloseBuffer,
    /// Switch to the next buffer tab.
    NextBuffer,
    /// Switch to the previous buffer tab.
    PrevBuffer,
    /// Toggle the file explorer sidebar.
    ToggleSidebar,
    /// Open the fuzzy file picker.
    OpenFilePicker,
    /// Quit the application.
    Quit,
    /// Undo the last edit.
    Undo,
    /// Redo the last undone edit.
    Redo,
    /// Set a status message.
    StatusMessage(String),
    /// Enable/disable relative line numbers.
    SetRelativeNumbers(bool),
    /// Delete text starting at the cursor in `direction` for `count` repetitions.
    DeleteMotion(MoveDirection, usize),
    /// Delete `count` whole lines starting at the cursor line (linewise), used
    /// by `dd`/`cc`/`yy` and Visual-line `d`. Handles the last-line and
    /// single-line buffer edge cases so no phantom empty line remains.
    DeleteLine { count: usize },
    /// Yank text starting at the cursor in `direction` for `count` repetitions.
    YankMotion(MoveDirection, usize),
    /// Delete text starting at the cursor in `direction` for `count` repetitions,
    /// then enter Insert mode.
    ChangeMotion(MoveDirection, usize),
}

/// Direction for cursor movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveDirection {
    Left,
    /// Move right, but stop at `line_len - 1` (last char on line).
    Right,
    /// Move right, allowing `col` to reach `line_len` (inclusive end of line).
    RightInclusive,
    Up,
    Down,
    LineStart,
    LineEnd,
    DocumentStart,
    DocumentEnd,
    WordForward,
    WordBackward,
    WordEnd,
    PageUp,
    PageDown,
    HalfPageUp,
    HalfPageDown,
}
