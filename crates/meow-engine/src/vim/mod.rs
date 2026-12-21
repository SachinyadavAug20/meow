use meow_core::{EditorCommand, KeyInput, Mode, Position};
use std::collections::HashMap;
pub mod command;
pub mod count;
pub mod dot_repeat;
pub mod file_picker;
pub mod insert;
pub mod jumplist;
pub mod leader;
pub mod motions;
pub mod motions_pending;
pub mod motions_pending_g;
pub mod normal;
pub mod normal_keys;
pub mod operators;
pub mod registers;
pub mod replace;
pub mod scroll;
pub mod scroll_z;
pub mod search;
pub mod setopt;
pub mod text_objects;
pub mod visual;
// ---------------------------------------------------------------------------
// Vim operator types
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Delete,
    Change,
    Yank,
    Indent,
    Outdent,
}
// ---------------------------------------------------------------------------
// Pending multi-key sequence state

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKey {
    None,
    /// Waiting for second 'g' (gg) or count+g
    G,
    /// `gr` waiting for `n` (`grn` → rename symbol under cursor).
    Gr,
    /// Waiting for `d` after `[` (`[d` → previous diagnostic).
    LBracket,
    /// Waiting for `d` after `]` (`]d` → next diagnostic).
    RBracket,
    /// f/F/t/T waiting for the target character. `operator` is set when the
    /// find was preceded by an operator (e.g. `df)`), in which case resolving
    /// the find performs the operation up to the found character.
    Find {
        forward: bool,
        till: bool,
        operator: Option<Operator>,
    },
    /// 'r' waiting for the replacement character
    ReplaceChar,
    /// 'i'/'a' waiting for text-object character (w, ", ', (, ), {, }, [, ])
    TextObject {
        inner: bool,
    },
    /// '"' waiting for a register name (a-z, 0, _, +, *).
    Register,
    /// `gc` waiting for a motion (or `c` for `gcc`).
    Comment,
    /// `m<char>` waiting for the mark name.
    MarkSet,
    /// `` `<char> `` / `'<char>` waiting for the mark name.
    MarkJump,
    /// `z` waiting for a viewport scroll command (`zz`, `zt`, `zb`, etc.).
    Z,
    /// `Z` waiting for `ZZ` (save+quit) or `ZQ` (force quit).
    BigZ,
    /// `<Space>b` waiting for `n` (next buffer), `p` (previous buffer), or `d` (close buffer).
    LeaderB,
    /// `q<char>` recording a macro into register `char`.
    MacroRecord(char),
    /// `@` waiting for the macro register to replay.
    MacroPlay,
    /// <Space> leader waiting for the leader key
    Leader,
    /// <Space>`f` waiting for a second char: `f` = fuzzy finder, `g` = live grep.
    LeaderF,
    /// <Space>`t` waiting for a second char: `h` = open the Theme Picker.
    LeaderT,
}

// ---------------------------------------------------------------------------
// Yank/delete register (defined in registers.rs)
// ---------------------------------------------------------------------------

pub use registers::{Register, RegisterKind, Registers};

/// Jump list for `Ctrl-o` (back) / `Ctrl-i` (forward) navigation.
#[derive(Debug, Clone, Default)]
pub struct JumpList {
    pub jumps: Vec<Position>,
    pub idx: usize,
}

// ---------------------------------------------------------------------------
// Vim modal state machine
// ---------------------------------------------------------------------------

pub struct VimEngine {
    pub mode: Mode,
    pub count: Option<usize>,
    pub operator: Option<Operator>,
    pub pending: PendingKey,
    pub register: Register,
    pub registers: Registers,
    pub marks: HashMap<char, Position>,
    pub recording_macro: Option<char>,
    pub macros: HashMap<char, Vec<KeyInput>>,
    pub last_macro: Option<char>,
    /// Keys buffered while recording a macro.
    pub macro_buffer: Vec<KeyInput>,
    /// Replay depth guard to prevent infinite macro recursion.
    pub macro_depth: u32,
    pub jumplist: JumpList,
    pub command_buf: String,
    pub search_buf: String,
    pub file_picker_selected: usize,
    /// Visual line range `(start, end)` remembered when `:` is pressed in
    /// Visual/VisualLine mode, used for `:'<,'>` ex-commands.
    pub visual_range: Option<(usize, usize)>,
    /// Replace-mode state: original text from cursor at session start.
    pub replace_original: String,
    /// Replace-mode cursor offset within `replace_original`.
    pub replace_pos: usize,
    /// Command-line completion matches (ex-commands and file paths).
    pub completion_matches: Vec<String>,
    /// Index into `completion_matches` for Tab cycling.
    pub completion_idx: usize,
    /// Search case override from `\c` (force insensitive) / `\C` (force
    /// sensitive) in the search buffer. `None` = use smart_case.
    pub search_force_ic: Option<bool>,
    pub last_search: Option<(String, bool)>, // (pattern, forward)
    /// Cursor position when search mode was entered, for `<Esc>` restore.
    pub search_origin: Position,
    pub last_find: Option<(bool, bool, char)>, // (forward, till, char)
    /// Register name pending after `"`, e.g. `"a`, `"0`, `"_`.
    pub pending_register: Option<char>,
    /// External OS clipboard text to use on the next paste (set by the UI
    /// layer when the external clipboard differs from meow's internal
    /// register). Consumed on first use by `paste_register()`.
    pub external_paste_text: Option<String>,
    /// Auto-insert closing brackets/quotes in Insert mode. Synced from
    /// `Workspace::autopairs`.
    pub autopairs: bool,
    /// Set by visual-mode `d`/`x` when the visual mode was `VisualLine`, so
    /// that `DeleteSelection` (which runs after `self.mode` is reset to
    /// `Normal`) still knows to delete whole lines linewise.
    pub visual_was_linewise: bool,
    /// Last mutating editor command, for `.` repeat.
    pub last_edit: Option<EditorCommand>,
    /// Dot-recording state: accumulating a `LastChange` for `.` repeat.
    pub dot_recording: bool,
    /// Commands accumulated during dot recording.
    pub dot_commands: Vec<EditorCommand>,
    /// Insert text captured during dot recording.
    pub dot_insert_text: String,
    /// Count captured at dot-recording start.
    pub dot_count: usize,
    /// The finalized `LastChange` ready for `.` replay.
    pub dot_change: Option<crate::vim::dot_repeat::LastChange>,
    /// After a Ctrl-o in Insert mode, return to Insert mode on the next
    /// Normal-mode key.
    pub pending_insert_return: bool,
    /// Sticky desired column (`curswant`): preserved across vertical motions
    /// over blank/short lines. `None` means not yet set. `Some(usize::MAX)`
    /// means "stick to end of line" (set by `$`).
    pub desired_col: Option<usize>,
}

impl Default for VimEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl VimEngine {
    pub fn new() -> Self {
        Self {
            mode: Mode::Normal,
            count: None,
            operator: None,
            pending: PendingKey::None,
            register: Register::default(),
            registers: Registers::default(),
            marks: HashMap::new(),
            recording_macro: None,
            macros: HashMap::new(),
            last_macro: None,
            macro_buffer: Vec::new(),
            macro_depth: 0,
            jumplist: JumpList::default(),
            command_buf: String::new(),
            search_buf: String::new(),
            file_picker_selected: 0,
            visual_range: None,
            replace_original: String::new(),
            replace_pos: 0,
            completion_matches: Vec::new(),
            completion_idx: 0,
            search_force_ic: None,
            last_search: None,
            search_origin: Position::origin(),
            last_find: None,
            pending_register: None,
            external_paste_text: None,
            autopairs: true,
            visual_was_linewise: false,
            last_edit: None,
            dot_recording: false,
            dot_commands: Vec::new(),
            dot_insert_text: String::new(),
            dot_count: 1,
            dot_change: None,
            pending_insert_return: false,
            desired_col: None,
        }
    }

    /// Process a single key input, returning a list of editor commands to execute.
    pub fn process_key(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match self.mode {
            Mode::Normal => cmds.extend(self.normal_mode(&key)),
            Mode::Insert => cmds.extend(self.insert_mode(&key)),
            Mode::Visual | Mode::VisualLine => cmds.extend(self.visual_mode(&key)),
            Mode::Command => cmds.extend(self.command_mode(&key)),
            Mode::Search { forward } => cmds.extend(self.search_mode(&key, forward)),
            Mode::Replace => cmds.extend(self.replace_mode(&key)),
            Mode::FilePicker => cmds.extend(self.file_picker_mode(&key)),
            Mode::FileExplorer | Mode::LiveGrep => {
                // These modes are handled by `EditorSession::handle_key` before
                // `process_key` is ever reached.
            }
        }

        cmds
    }

    /// Get the current mode label for the status bar.
    pub fn mode_label(&self) -> &'static str {
        self.mode.label()
    }

    /// Get a short display of any pending multi-key sequence (e.g. `d`, `g`,
    /// `<Space>`), for the status bar.
    pub fn pending_display(&self) -> Option<String> {
        let count = self.count.map(|c| c.to_string()).unwrap_or_default();
        let key: String = match self.pending {
            PendingKey::None => return None,
            PendingKey::G => "g".into(),
            PendingKey::Gr => "gr".into(),
            PendingKey::LBracket => "[".into(),
            PendingKey::RBracket => "]".into(),
            PendingKey::Find {
                forward: true,
                till: false,
                ..
            } => "f".into(),
            PendingKey::Find {
                forward: false,
                till: false,
                ..
            } => "F".into(),
            PendingKey::Find {
                forward: true,
                till: true,
                ..
            } => "t".into(),
            PendingKey::Find {
                forward: false,
                till: true,
                ..
            } => "T".into(),
            PendingKey::ReplaceChar => "r".into(),
            PendingKey::TextObject { inner: true } => "i".into(),
            PendingKey::TextObject { inner: false } => "a".into(),
            PendingKey::Register => "\"".into(),
            PendingKey::Comment => "gc".into(),
            PendingKey::MarkSet => "m".into(),
            PendingKey::MarkJump => "`".into(),
            PendingKey::Z => "z".into(),
            PendingKey::BigZ => "Z".into(),
            PendingKey::MacroRecord(reg) => format!("q{reg}"),
            PendingKey::MacroPlay => "@".into(),
            PendingKey::Leader => "<Space>".into(),
            PendingKey::LeaderF => "<Space>f".into(),
            PendingKey::LeaderB => "<Space>b".into(),
            PendingKey::LeaderT => "<Space>th".into(),
        };
        Some(format!("{count}{key}"))
    }
}
