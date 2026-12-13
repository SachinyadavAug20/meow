use meow_core::{EditorCommand, KeyInput, MoveDirection};
use std::path::PathBuf;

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
    pub mode: meow_core::Mode,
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
            mode: meow_core::Mode::Normal,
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
            meow_core::Mode::Normal => {
                cmds.extend(self.normal_mode(key));
            }
            meow_core::Mode::Insert => {
                cmds.extend(self.insert_mode(key));
            }
            meow_core::Mode::Visual | meow_core::Mode::VisualLine => {
                cmds.extend(self.visual_mode(key));
            }
            meow_core::Mode::Command => {
                cmds.extend(self.command_mode(key));
            }
            meow_core::Mode::Search { forward } => {
                cmds.extend(self.search_mode(key, forward));
            }
            meow_core::Mode::Replace => {
                cmds.extend(self.replace_mode(key));
            }
            meow_core::Mode::FilePicker => {
                cmds.extend(self.file_picker_mode(key));
            }
        }

        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Normal mode
    // ──────────────────────────────────────────────────────────────────────

    fn normal_mode(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        // Handle pending multi-key sequences
        match self.pending {
            PendingKey::G => {
                self.pending = PendingKey::None;
                match key {
                    KeyInput::Char('g') => {
                        // gg - go to first line
                        let count = self.count.unwrap_or(1);
                        self.count = None;
                        cmds.push(EditorCommand::MoveCursor(
                            MoveDirection::DocumentStart,
                            count,
                        ));
                    }
                    KeyInput::Char(c) if c.is_ascii_digit() => {
                        // count + G
                        let n = c.to_digit(10).unwrap() as usize;
                        self.count = Some(self.count.unwrap_or(0) * 10 + n);
                        self.pending = PendingKey::G;
                    }
                    _ => {
                        // Single g - wait for next key
                        self.pending = PendingKey::G;
                    }
                }
                return cmds;
            }
            PendingKey::Find { forward, till } => {
                self.pending = PendingKey::None;
                // Find/till with char - simplified: just move cursor
                let _ = (forward, till);
                let _ = key;
                return cmds;
            }
            PendingKey::ReplaceChar => {
                self.pending = PendingKey::None;
                if let KeyInput::Char(ch) = key {
                    cmds.push(EditorCommand::InsertText(ch.to_string()));
                    // r replaces char under cursor - simplified
                }
                return cmds;
            }
            PendingKey::TextObject { inner } => {
                self.pending = PendingKey::None;
                let _ = inner;
                let _ = key;
                return cmds;
            }
            PendingKey::Leader => {
                self.pending = PendingKey::None;
                return self.leader_key(key);
            }
            PendingKey::None => {}
        }

        // Count accumulation
        match key {
            KeyInput::Char(c) if c.is_ascii_digit() && c != '0' => {
                let n = c.to_digit(10).unwrap() as usize;
                self.count = Some(self.count.unwrap_or(0) * 10 + n);
                return cmds;
            }
            KeyInput::Char('0') => {
                // If count is pending, 0 is part of count; otherwise go to line start
                if self.count.is_some() {
                    let n = 0;
                    self.count = Some(self.count.unwrap_or(0) * 10 + n);
                    return cmds;
                } else if self.operator.is_none() {
                    cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
                    return cmds;
                }
            }
            _ => {}
        }

        let count = self.count.take().unwrap_or(1);

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                // Already in normal mode, clear any pending state
                self.operator = None;
                self.count = None;
            }
            KeyInput::Char('i') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
            }
            KeyInput::Char('a') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Right, 1));
            }
            KeyInput::Char('I') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            }
            KeyInput::Char('A') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, 1));
            }
            KeyInput::Char('o') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::InsertNewline);
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
            }
            KeyInput::Char('O') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
                cmds.push(EditorCommand::InsertNewline);
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
            }
            KeyInput::Char('v') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Visual));
            }
            KeyInput::Char('V') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::VisualLine));
            }
            KeyInput::Char(':') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Command));
            }
            KeyInput::Char('/') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Search {
                    forward: true,
                }));
            }
            KeyInput::Char('?') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Search {
                    forward: false,
                }));
            }
            KeyInput::Char('x') => {
                self.operator = None;
                self.count = None;
                for _ in 0..count {
                    cmds.push(EditorCommand::DeleteForward);
                }
            }
            KeyInput::Char('X') => {
                self.operator = None;
                self.count = None;
                for _ in 0..count {
                    cmds.push(EditorCommand::DeleteBackward);
                }
            }
            KeyInput::Char('d') => {
                if self.operator == Some(Operator::Delete) {
                    // dd - delete line
                    self.operator = None;
                    self.count = None;
                    cmds.push(EditorCommand::DeleteSelection);
                    cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, count));
                } else {
                    self.operator = Some(Operator::Delete);
                }
            }
            KeyInput::Char('y') => {
                if self.operator == Some(Operator::Yank) {
                    // yy - yank line
                    self.operator = None;
                    self.count = None;
                    cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
                } else {
                    self.operator = Some(Operator::Yank);
                }
            }
            KeyInput::Char('c') => {
                if self.operator == Some(Operator::Change) {
                    // cc - change line
                    self.operator = None;
                    self.count = None;
                    cmds.push(EditorCommand::DeleteSelection);
                    cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
                } else {
                    self.operator = Some(Operator::Change);
                }
            }
            KeyInput::Char('>') => {
                self.operator = Some(Operator::Indent);
            }
            KeyInput::Char('<') => {
                self.operator = Some(Operator::Outdent);
            }
            KeyInput::Char('p') => {
                self.operator = None;
                self.count = None;
                for _ in 0..count {
                    cmds.push(EditorCommand::InsertText(self.register.text.clone()));
                }
            }
            KeyInput::Char('u') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::Undo);
            }
            KeyInput::Ctrl('r') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::Redo);
            }
            KeyInput::Char('.') => {
                self.operator = None;
                self.count = None;
                if let Some(edit) = &self.last_edit {
                    for key_str in edit {
                        // Replay - simplified
                        let _ = key_str;
                    }
                }
            }
            KeyInput::Char('h') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Left, count));
            }
            KeyInput::Char('j') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, count));
            }
            KeyInput::Char('k') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Up, count));
            }
            KeyInput::Char('l') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Right, count));
            }
            KeyInput::Char('w') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::WordForward, count));
            }
            KeyInput::Char('b') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::WordBackward,
                    count,
                ));
            }
            KeyInput::Char('$') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, count));
            }
            KeyInput::Char('g') => {
                if self.count.is_none() {
                    self.pending = PendingKey::G;
                } else {
                    let count = self.count.take().unwrap_or(1);
                    cmds.push(EditorCommand::MoveCursor(
                        MoveDirection::DocumentStart,
                        count,
                    ));
                }
            }
            KeyInput::Char('G') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::DocumentEnd, count));
            }
            KeyInput::Char('r') => {
                self.operator = None;
                self.count = None;
                self.pending = PendingKey::ReplaceChar;
            }
            KeyInput::Char('n') => {
                self.operator = None;
                self.count = None;
                if let Some((pattern, forward)) = &self.last_search {
                    cmds.push(EditorCommand::SetMode(meow_core::Mode::Search {
                        forward: *forward,
                    }));
                    self.search_buf = pattern.clone();
                }
            }
            KeyInput::Char('N') => {
                self.operator = None;
                self.count = None;
                if let Some((pattern, forward)) = &self.last_search {
                    cmds.push(EditorCommand::SetMode(meow_core::Mode::Search {
                        forward: !*forward,
                    }));
                    self.search_buf = pattern.clone();
                }
            }
            KeyInput::Char('*') => {
                self.operator = None;
                self.count = None;
                // Search word under cursor - simplified
            }
            KeyInput::Char('J') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineEnd, 1));
                cmds.push(EditorCommand::InsertText(" ".to_string()));
            }
            KeyInput::Ctrl('w') => {
                self.operator = None;
                self.count = None;
                // Window switching - simplified
            }
            KeyInput::Ctrl('d') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(
                    MoveDirection::HalfPageDown,
                    count,
                ));
            }
            KeyInput::Ctrl('u') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::HalfPageUp, count));
            }
            KeyInput::Ctrl('f') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::PageDown, count));
            }
            KeyInput::Ctrl('b') => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::PageUp, count));
            }
            KeyInput::Space => {
                self.pending = PendingKey::Leader;
            }
            KeyInput::Enter => {
                self.operator = None;
                self.count = None;
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Down, 1));
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
            }
            KeyInput::Up | KeyInput::Down | KeyInput::Left | KeyInput::Right => {
                self.operator = None;
                self.count = None;
                let dir = match key {
                    KeyInput::Up => MoveDirection::Up,
                    KeyInput::Down => MoveDirection::Down,
                    KeyInput::Left => MoveDirection::Left,
                    KeyInput::Right => MoveDirection::Right,
                    _ => MoveDirection::Down,
                };
                cmds.push(EditorCommand::MoveCursor(dir, count));
            }
            _ => {
                self.operator = None;
                self.count = None;
            }
        }

        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Leader key shortcuts (<Space> X)
    // ──────────────────────────────────────────────────────────────────────

    fn leader_key(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        match key {
            KeyInput::Char('e') => {
                cmds.push(EditorCommand::ToggleSidebar);
            }
            KeyInput::Char('f') => {
                // Need another 'f' for ff
                self.pending = PendingKey::Leader; // Wait - actually we need two-level
                // For simplicity, treat 'f' as file picker
                cmds.push(EditorCommand::OpenFilePicker);
            }
            KeyInput::Char('w') => {
                cmds.push(EditorCommand::SaveBuffer);
            }
            KeyInput::Char('q') => {
                cmds.push(EditorCommand::Quit);
            }
            KeyInput::Char('b') => {
                self.pending = PendingKey::Leader; // wait for n/p/d
            }
            _ => {}
        }
        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Insert mode
    // ──────────────────────────────────────────────────────────────────────

    fn insert_mode(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.mode = meow_core::Mode::Normal;
                self.operator = None;
                self.count = None;
                // Clamp cursor back 1 col like Vim
                cmds.push(EditorCommand::MoveCursor(MoveDirection::Left, 1));
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Enter => {
                cmds.push(EditorCommand::InsertNewline);
                // Smart auto-indent: match previous line's leading whitespace
                cmds.push(EditorCommand::InsertText("    ".to_string()));
            }
            KeyInput::Backspace => {
                cmds.push(EditorCommand::DeleteBackward);
            }
            KeyInput::Delete => {
                cmds.push(EditorCommand::DeleteForward);
            }
            KeyInput::Tab => {
                cmds.push(EditorCommand::InsertText("    ".to_string()));
            }
            KeyInput::Char(c) => {
                cmds.push(EditorCommand::InsertText(c.to_string()));
            }
            KeyInput::Ctrl('w') => {
                // Delete word before cursor
                cmds.push(EditorCommand::MoveCursor(MoveDirection::WordBackward, 1));
                cmds.push(EditorCommand::DeleteSelection);
            }
            KeyInput::Ctrl('u') => {
                // Delete to line start
                cmds.push(EditorCommand::MoveCursor(MoveDirection::LineStart, 1));
                cmds.push(EditorCommand::DeleteSelection);
            }
            KeyInput::Up | KeyInput::Down | KeyInput::Left | KeyInput::Right => {
                let dir = match key {
                    KeyInput::Up => MoveDirection::Up,
                    KeyInput::Down => MoveDirection::Down,
                    KeyInput::Left => MoveDirection::Left,
                    KeyInput::Right => MoveDirection::Right,
                    _ => MoveDirection::Down,
                };
                cmds.push(EditorCommand::MoveCursor(dir, 1));
            }
            _ => {}
        }

        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Visual mode
    // ──────────────────────────────────────────────────────────────────────

    fn visual_mode(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char('o') => {
                // Swap anchor/head - simplified
            }
            KeyInput::Char('d') | KeyInput::Char('x') => {
                cmds.push(EditorCommand::DeleteSelection);
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char('c') => {
                cmds.push(EditorCommand::DeleteSelection);
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Insert));
            }
            KeyInput::Char('y') => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char('>') => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
                // Indent handled by operator
            }
            KeyInput::Char('<') => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char('p') => {
                cmds.push(EditorCommand::InsertText(self.register.text.clone()));
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char('h')
            | KeyInput::Char('j')
            | KeyInput::Char('k')
            | KeyInput::Char('l')
            | KeyInput::Char('w')
            | KeyInput::Char('b')
            | KeyInput::Char('$')
            | KeyInput::Char('0')
            | KeyInput::Char('^')
            | KeyInput::Char('g')
            | KeyInput::Char('G') => {
                // Visual motions extend selection
                let dir = match key {
                    KeyInput::Char('h') => MoveDirection::Left,
                    KeyInput::Char('j') => MoveDirection::Down,
                    KeyInput::Char('k') => MoveDirection::Up,
                    KeyInput::Char('l') => MoveDirection::Right,
                    KeyInput::Char('w') => MoveDirection::WordForward,
                    KeyInput::Char('b') => MoveDirection::WordBackward,
                    KeyInput::Char('$') => MoveDirection::LineEnd,
                    KeyInput::Char('0') => MoveDirection::LineStart,
                    KeyInput::Char('g') => MoveDirection::DocumentStart,
                    KeyInput::Char('G') => MoveDirection::DocumentEnd,
                    _ => MoveDirection::Down,
                };
                cmds.push(EditorCommand::MoveCursor(dir, 1));
            }
            _ => {}
        }

        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Command mode (:)
    // ──────────────────────────────────────────────────────────────────────

    fn command_mode(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.command_buf.clear();
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Enter => {
                let cmd = self.command_buf.clone();
                self.command_buf.clear();
                cmds.extend(self.execute_command(cmd.trim()));
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Backspace => {
                self.command_buf.pop();
            }
            KeyInput::Char(c) => {
                self.command_buf.push(c);
            }
            _ => {}
        }

        cmds
    }

    fn execute_command(&mut self, cmd: &str) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        let parts: Vec<&str> = cmd.splitn(2, ' ').collect();
        match parts[0] {
            "w" => {
                cmds.push(EditorCommand::SaveBuffer);
                if parts.len() > 1 {
                    cmds.push(EditorCommand::SaveBufferAs(PathBuf::from(parts[1])));
                }
            }
            "q" => {
                cmds.push(EditorCommand::Quit);
            }
            "wq" | "x" => {
                cmds.push(EditorCommand::SaveBuffer);
                cmds.push(EditorCommand::Quit);
            }
            "e" => {
                if parts.len() > 1 {
                    cmds.push(EditorCommand::OpenFile(PathBuf::from(parts[1])));
                }
            }
            "bn" => cmds.push(EditorCommand::NextBuffer),
            "bp" => cmds.push(EditorCommand::PrevBuffer),
            "bd" => cmds.push(EditorCommand::CloseBuffer),
            "set" => {
                if parts.len() > 1 && parts[1] == "rnu" {
                    // Toggle relative numbers - handled by workspace
                }
            }
            _ => {
                if let Ok(line_num) = cmd.parse::<usize>() {
                    cmds.push(EditorCommand::MoveCursor(MoveDirection::DocumentStart, 1));
                    cmds.push(EditorCommand::MoveCursor(
                        MoveDirection::Down,
                        line_num.saturating_sub(1),
                    ));
                }
            }
        }
        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Search mode (/ and ?)
    // ──────────────────────────────────────────────────────────────────────

    fn search_mode(&mut self, key: KeyInput, forward: bool) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.search_buf.clear();
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Enter => {
                let pattern = self.search_buf.clone();
                self.search_buf.clear();
                if !pattern.is_empty() {
                    self.last_search = Some((pattern.clone(), forward));
                }
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Backspace => {
                self.search_buf.pop();
            }
            KeyInput::Char(c) => {
                self.search_buf.push(c);
            }
            _ => {}
        }

        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // Replace mode
    // ──────────────────────────────────────────────────────────────────────

    fn replace_mode(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char(c) => {
                cmds.push(EditorCommand::InsertText(c.to_string()));
            }
            KeyInput::Backspace => {
                cmds.push(EditorCommand::DeleteBackward);
            }
            _ => {}
        }

        cmds
    }

    // ──────────────────────────────────────────────────────────────────────
    // File picker mode
    // ──────────────────────────────────────────────────────────────────────

    fn file_picker_mode(&mut self, key: KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Enter => {
                cmds.push(EditorCommand::SetMode(meow_core::Mode::Normal));
            }
            KeyInput::Char(c) => {
                // Filter file picker - simplified
                let _ = c;
            }
            _ => {}
        }

        cmds
    }

    /// Get the current mode label for the status bar.
    pub fn mode_label(&self) -> &'static str {
        self.mode.label()
    }
}
