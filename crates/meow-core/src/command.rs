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
    Right,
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
