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
    /// Operator + find: `d`/`c`/`y` followed by `f`/`F`/`t`/`T`. Operates on the
    /// range from the cursor to the found character.
    FindOp {
        operator: char,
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
    /// Substitute `:s/old/new/` / `:%s/old/new/g` / `:'<,'>s/old/new/g`.
    /// `whole_buffer` = `%` range, `global` = replace all occurrences on the line(s).
    /// `range_start`/`range_end` = visual line range (inclusive) for `:'<,'>`.
    /// `confirm` = prompt `(y/n/a/q)` for each match (`c` flag).
    Substitute {
        pattern: String,
        replacement: String,
        global: bool,
        whole_buffer: bool,
        range_start: usize,
        range_end: usize,
        confirm: bool,
    },
    /// Read a file and insert its lines below the cursor (`:r <file>`).
    ReadFile(PathBuf),
    /// Read shell command output and insert lines below the cursor (`:r !<cmd>`).
    ReadShell(String),
    /// Execute a shell command and display output (`:!<cmd>`).
    Shell(String),
    /// Set/unset a boolean editor option (`:set ic`, `:set noic`, `:set invwrap`).
    SetOption(String, bool),
    /// Open the help buffer (`:help` / `<F1>`).
    Help,
    /// Set the selection directly.
    SetSelection(crate::Selection),
    /// Swap the selection anchor and head (visual-mode `o`).
    SwapSelection,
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
    /// Switch to buffer tab at `idx` (0-based).
    SwitchBuffer(usize),
    /// Switch to the next buffer tab.
    NextBuffer,
    /// Switch to the previous buffer tab.
    PrevBuffer,
    /// Toggle the file explorer sidebar.
    ToggleSidebar,
    /// Open the fuzzy file picker.
    OpenFilePicker,
    /// Switch the editor theme by id (empty string opens the Theme Picker).
    SetTheme(String),
    /// Reload global + workspace config from disk.
    ConfigReload,
    /// Open the global user config (`~/.config/meow/config.toml`) in a tab.
    ConfigOpenGlobal,
    /// Initialize + open the workspace config (`<root>/.meow/config.toml`).
    ConfigOpenLocal,
    /// Quit the application. If `force`, ignore dirty buffers.
    Quit { force: bool },
    /// Quit all tabs. If `force`, discard all unsaved changes and exit
    /// immediately; if any tab is dirty, refuse and focus the first dirty tab.
    QuitAll { force: bool },
    /// Save all dirty named tabs and quit the application.
    QuitAllSave,
    /// Close the current buffer tab, force-discarding unsaved changes.
    CloseTabForce,
    /// Close all other tabs (keep active tab and any dirty tabs).
    CloseOtherTabs,
    /// Reload the active file from disk. If `force`, reload even if dirty.
    ReloadFile { force: bool },
    /// Write the active buffer to `<path>`, attach the path, re-detect
    /// language/syntax, update tab title & breadcrumb, and refresh Explorer.
    WriteToPath(PathBuf),
    /// Undo the last edit.
    Undo,
    /// Redo the last undone edit.
    Redo,
    /// Undo all changes on the current line (`U`).
    LineUndo,
    /// Begin a nestable undo transaction. Emitted by the Vim engine before an
    /// insert-mode entry that is preceded by a buffer mutation (e.g. `o`, `O`,
    /// `cc`, `C`, `s`, `c<motion>`) so the mutation and subsequent insert-mode
    /// edits are grouped into one atomic undo step. Plain `i`/`a` entry is
    /// still begun by `SetMode(Insert)` via `begin_insert_session`.
    BeginUndoTransaction,
    /// Commit the current undo transaction.
    EndUndoTransaction,
    /// Set a status message.
    StatusMessage(String),
    /// Show file info (`:file` / `g<C-g>`).
    FileInfo,
    /// Enable/disable relative line numbers.
    SetRelativeNumbers(bool),
    /// Enable/disable soft line wrapping.
    SetWrap(bool),
    /// Toggle soft line wrapping (`:set invwrap`).
    ToggleWrap,
    /// Enable/disable the code-bar minimap.
    SetMinimap(bool),
    /// Set the scrolloff margin (`:set so=N`).
    SetScrolloff(usize),
    /// Scroll the viewport without moving the cursor (unless it leaves the
    /// viewport). UI-agnostic viewport command.
    ViewportScroll(ViewportScroll),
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
    /// Insert a newline at the current cursor, copying the previous line's
    /// leading whitespace (smart auto-indent).
    InsertNewlineAutoIndent,
    /// Open a new line below the current line, copying its leading whitespace,
    /// then enter Insert mode (`o`).
    OpenLineBelow,
    /// Delete the word before the cursor (Insert-mode Ctrl-w).
    DeleteWordBackward,
    /// Delete from cursor to start of line (Insert-mode Ctrl-u).
    DeleteToLineStart,
    /// Indent the current line (Insert-mode Ctrl-t).
    IndentLine,
    /// Dedent the current line (Insert-mode Ctrl-d).
    DedentLine,
    /// Open a new line above the current line, copying its leading whitespace,
    /// then enter Insert mode (`O`).
    OpenLineAbove,
    /// Join the current line with the next line. If `add_space` is true, insert
    /// a single space between them (unless the current line ends with whitespace
    /// or the next line begins with whitespace); otherwise join with no space and
    /// no trimming (`J` / `gJ`).
    JoinLines { add_space: bool },
    /// Replace the character under the cursor with `ch` in place, without moving
    /// the cursor (`r<c>`). No-op on an empty line.
    ReplaceChar(char),
    /// Clear the current line's content while preserving its leading whitespace,
    /// yank the line linewise, and enter Insert mode at the first non-blank
    /// column (`S` / `cc`).
    ChangeLine,
    /// Put register text. `after = true` pastes after the cursor (charwise) or
    /// below the current line (linewise); `after = false` pastes before the
    /// cursor or above the current line (`p` / `P`).
    Put { after: bool },
    /// Delete the character after (`after = true`, `x`) or before (`after =
    /// false`, `X`) the cursor, yanking it charwise into the unnamed register,
    /// then clamping the cursor to the end of line.
    DeleteChar { after: bool },
    /// Toggle the case of the character under the cursor and advance one
    /// position right (`~`). No-op at end of line.
    ToggleCase,
    /// Jump to the matching bracket (`%`). Scans forward on the current line
    /// for the first bracket when the cursor is not on one.
    MatchBracket,
    /// Write selected lines to a file (`:'<,'>w <file>`).
    WriteRange {
        start_line: usize,
        end_line: usize,
        path: PathBuf,
    },
    /// Delete selected lines (`:'<,'>d`).
    DeleteRange { start_line: usize, end_line: usize },
    /// Yank selected lines (`:'<,'>y`).
    YankRange { start_line: usize, end_line: usize },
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
    /// Forward whitespace-delimited WORD (`W`).
    WordForwardBig,
    WordBackward,
    /// Backward whitespace-delimited WORD (`B`).
    WordBackwardBig,
    WordEnd,
    /// End of current/next whitespace-delimited WORD (`E`).
    WordEndBig,
    /// First non-blank character of the current line (`^`, `I`).
    FirstNonBlank,
    /// Last non-blank character of the current line (`g_`).
    LastNonBlank,
    PageUp,
    PageDown,
    HalfPageUp,
    HalfPageDown,
    ParagraphBackward,
    ParagraphForward,
}
/// Viewport scroll commands: scroll the editor viewport without necessarily
/// moving the cursor. These are UI-agnostic and live in meow-core so the
/// engine and UI can agree on scroll semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportScroll {
    /// `zz` — center cursor line vertically in viewport.
    CenterCursor,
    /// `z.` — center cursor line and move cursor to first non-blank char.
    CenterCursorFirstNonBlank,
    /// `zt` — scroll cursor line to top of viewport (respecting scrolloff).
    TopCursor,
    /// `z<CR>` — scroll cursor line to top and move cursor to first non-blank char.
    TopCursorFirstNonBlank,
    /// `zb` — scroll cursor line to bottom of viewport (respecting scrolloff).
    BottomCursor,
    /// `z-` — scroll cursor line to bottom and move cursor to first non-blank char.
    BottomCursorFirstNonBlank,
    /// `Ctrl-e` — scroll viewport down N lines; clamp cursor only if it leaves viewport.
    ScrollLinesDown(usize),
    /// `Ctrl-y` — scroll viewport up N lines; clamp cursor only if it leaves viewport.
    ScrollLinesUp(usize),
    /// `Ctrl-d` — scroll half-page down (and move cursor down by half-page).
    HalfPageDown(Option<usize>),
    /// `Ctrl-u` — scroll half-page up (and move cursor up by half-page).
    HalfPageUp(Option<usize>),
    /// `Ctrl-f` / `PageDown` — scroll full page down.
    PageDown(usize),
    /// `Ctrl-b` / `PageUp` — scroll full page up.
    PageUp(usize),
    /// `H` — move cursor to top (or N-th from top) visible line in viewport.
    CursorToScreenTop(usize),
    /// `M` — move cursor to middle visible line in viewport.
    CursorToScreenMiddle,
    /// `L` — move cursor to bottom (or N-th from bottom) visible line in viewport.
    CursorToScreenBottom(usize),
}
