use meow_core::{EditorCommand, KeyInput, Mode};

#[cfg(test)]
use meow_core::MoveDirection;

pub mod command;
pub mod file_picker;
pub mod insert;
pub mod leader;
pub mod motions;
pub mod normal;
pub mod operators;
pub mod replace;
pub mod search;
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
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKey {
    None,
    /// Waiting for second 'g' (gg) or count+g
    G,
    /// f/F/t/T waiting for the target character
    Find {
        forward: bool,
        till: bool,
    },
    /// 'r' waiting for the replacement character
    ReplaceChar,
    /// 'i'/'a' waiting for text-object character (w, ", ', (, ), {, }, [, ])
    TextObject {
        inner: bool,
    },
    /// <Space> leader waiting for the leader key
    Leader,
}

// ---------------------------------------------------------------------------
// Yank/delete register
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct Register {
    pub text: String,
    pub linewise: bool,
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
    pub command_buf: String,
    pub search_buf: String,
    pub last_search: Option<(String, bool)>, // (pattern, forward)
    pub last_edit: Option<Vec<String>>,      // for . repeat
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
            command_buf: String::new(),
            search_buf: String::new(),
            last_search: None,
            last_edit: None,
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
        let key = match self.pending {
            PendingKey::None => return None,
            PendingKey::G => "g",
            PendingKey::Find {
                forward: true,
                till: false,
            } => "f",
            PendingKey::Find {
                forward: false,
                till: false,
            } => "F",
            PendingKey::Find {
                forward: true,
                till: true,
            } => "t",
            PendingKey::Find {
                forward: false,
                till: true,
            } => "T",
            PendingKey::ReplaceChar => "r",
            PendingKey::TextObject { inner: true } => "i",
            PendingKey::TextObject { inner: false } => "a",
            PendingKey::Leader => "<Space>",
        };
        Some(format!("{count}{key}"))
    }
}
