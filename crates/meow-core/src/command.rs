use crate::Position;
use std::path::PathBuf;
/// Commands dispatched to the editor engine from UI or Vim engine.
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
    /// Move to next/prev occurrence of `ch` on current line. `forward` = `f`/`t`, `till` = stop before char (`t`/`T`).
    FindChar {
        forward: bool,
        till: bool,
        ch: char,
        count: usize,
    },
    /// Operator + find: `d`/`c`/`y` followed by `f`/`F`/`t`/`T`. Operates on range from cursor to found char.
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
    IncNumber {
        count: usize,
    },
    /// Decrement the number under/after the cursor (`Ctrl-x`).
    DecNumber {
        count: usize,
    },
    /// Jump to next/prev match of last search pattern.
    FindNext {
        forward: bool,
    },
    /// Search for word under cursor, then jump to next match.
    SearchWord {
        forward: bool,
    },
    /// Clear last search pattern and highlights (`:noh`).
    ClearSearch,
    /// Set a mark (`m<a-z>`).
    SetMark(char),
    /// Jump to a mark (`` `<a-z> ``).
    JumpToMark(char),
    /// Substitute `:s/old/new/` / `:%s/old/new/g`. `whole_buffer` = `%` range, `global` = replace all on line(s).
    /// `range_start`/`range_end` = visual line range for `:'<,'>`. `confirm` = prompt per match (`c` flag).
    Substitute {
        pattern: String,
        replacement: String,
        global: bool,
        whole_buffer: bool,
        range_start: usize,
        range_end: usize,
        confirm: bool,
    },
    /// Read a file and insert its lines below cursor (`:r <file>`).
    ReadFile(PathBuf),
    /// Read shell command output and insert lines below cursor (`:r !<cmd>`).
    ReadShell(String),
    /// Execute shell command and display output (`:!<cmd>`).
    Shell(String),
    /// Set/unset boolean editor option (`:set ic`, `:set noic`, `:set invwrap`).
    SetOption(String, bool),
    /// Open help buffer (`:help` / `<F1>`).
    Help,
    /// Set the selection directly.
    SetSelection(crate::Selection),
    /// Swap selection anchor and head (visual-mode `o`).
    SwapSelection,
    /// Change editor mode.
    SetMode(crate::Mode),
    /// Save active buffer.
    SaveBuffer,
    /// Save active buffer to specific path.
    SaveBufferAs(PathBuf),
    /// Open file in new buffer tab.
    OpenFile(PathBuf),
    /// Close current buffer tab.
    CloseBuffer,
    /// Switch to buffer tab at `idx` (0-based).
    SwitchBuffer(usize),
    /// Switch to next buffer tab.
    NextBuffer,
    /// Switch to previous buffer tab.
    PrevBuffer,
    /// Toggle file explorer sidebar.
    ToggleSidebar,
    /// Open fuzzy file picker.
    OpenFilePicker,
    /// Switch editor theme by id (empty string opens Theme Picker).
    SetTheme(String),
    /// Reload global + workspace config from disk.
    ConfigReload,
    /// Open global user config (`~/.config/meow/config.toml`) in a tab.
    ConfigOpenGlobal,
    /// Initialize + open workspace config (`<root>/.meow/config.toml`).
    ConfigOpenLocal,
    /// Quit application. If `force`, ignore dirty buffers.
    Quit {
        force: bool,
    },
    /// Quit all tabs. If `force`, discard all unsaved changes and exit immediately.
    QuitAll {
        force: bool,
    },
    /// Save all dirty named tabs and quit application.
    QuitAllSave,
    /// Close current buffer tab, force-discarding unsaved changes.
    CloseTabForce,
    /// Close all other tabs (keep active tab and dirty tabs).
    CloseOtherTabs,
    /// Reload active file from disk. If `force`, reload even if dirty.
    ReloadFile {
        force: bool,
    },
    /// Write active buffer to `<path>`, attach path, re-detect language/syntax, update tab title & breadcrumb, refresh Explorer.
    WriteToPath(PathBuf),
    /// Undo last edit.
    Undo,
    /// Redo last undone edit.
    Redo,
    /// Undo all changes on current line (`U`).
    LineUndo,
    /// Begin nestable undo transaction. Emitted before insert-mode entry preceded by buffer mutation.
    BeginUndoTransaction,
    /// Commit current undo transaction.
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
    /// Enable/disable code-bar minimap.
    SetMinimap(bool),
    /// Set scrolloff margin (`:set so=N`).
    SetScrolloff(usize),
    /// Scroll viewport without moving cursor (unless it leaves viewport). UI-agnostic viewport command.
    ViewportScroll(ViewportScroll),
    /// Delete text starting at cursor in `direction` for `count` repetitions.
    DeleteMotion(MoveDirection, usize),
    /// Delete `count` whole lines starting at cursor line (linewise); used by `dd`/`cc`/`yy` and Visual-line `d`.
    DeleteLine {
        count: usize,
    },
    IndentMotion(MoveDirection, usize),
    OutdentMotion(MoveDirection, usize),
    /// Yank text starting at cursor in `direction` for `count` repetitions.
    YankMotion(MoveDirection, usize),
    /// Delete text starting at cursor in `direction` for `count` repetitions, then enter Insert mode.
    ChangeMotion(MoveDirection, usize),
    /// Insert newline at cursor, copying previous line's leading whitespace (smart auto-indent).
    InsertNewlineAutoIndent,
    /// Open new line below current line, copying leading whitespace, then enter Insert mode (`o`).
    OpenLineBelow,
    /// Delete word before cursor (Insert-mode Ctrl-w).
    DeleteWordBackward,
    /// Delete from cursor to start of line (Insert-mode Ctrl-u).
    DeleteToLineStart,
    /// Indent current line (Insert-mode Ctrl-t).
    IndentLine,
    /// Dedent current line (Insert-mode Ctrl-d).
    DedentLine,
    /// Open new line above current line, copying leading whitespace, then enter Insert mode (`O`).
    OpenLineAbove,
    /// Join current line with next. If `add_space`, insert single space between them (unless line ends with whitespace or next begins with whitespace); otherwise join with no space and no trim (`J` / `gJ`).
    JoinLines {
        add_space: bool,
    },
    /// Replace char under cursor with `ch` in place, without moving cursor (`r<c>`). No-op on empty line.
    ReplaceChar(char),
    /// Clear current line content preserving leading whitespace, yank line linewise, enter Insert mode at first non-blank (`S` / `cc`).
    ChangeLine,
    /// Put register text. `after = true` pastes after cursor (charwise) or below line (linewise); `after = false` pastes before cursor or above line (`p` / `P`).
    Put {
        after: bool,
    },
    /// Delete char after (`after = true`, `x`) or before (`after = false`, `X`) cursor, yanking charwise into unnamed register, clamping cursor to end of line.
    DeleteChar {
        after: bool,
    },
    /// Toggle case of char under cursor and advance right (`~`). No-op at end of line.
    ToggleCase,
    /// Jump to matching bracket (`%`). Scans forward on current line for first bracket when cursor not on one.
    MatchBracket,
    /// Write selected lines to file (`:'<,'>w <file>`).
    WriteRange {
        start_line: usize,
        end_line: usize,
        path: PathBuf,
    },
    /// Delete selected lines (`:'<,'>d`).
    DeleteRange {
        start_line: usize,
        end_line: usize,
    },
    /// Yank selected lines (`:'<,'>y`).
    YankRange {
        start_line: usize,
        end_line: usize,
    },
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
