use meow_core::{EditorCommand, KeyInput, Mode, Position, Selection};

use crate::explorer::FileExplorer;
use crate::explorer_cmd::handle_explorer_key;
use crate::grep::LiveGrep;
use crate::vim::VimEngine;
use crate::workspace::Workspace;

/// The single entry point for all key handling in the editor.
///
/// Owning both the workspace and the Vim engine in one struct eliminates the
/// split-brain dispatch that previously existed between `view.rs` and
/// `workspace_commands.rs`.
pub struct EditorSession {
    pub workspace: Workspace,
    pub vim: VimEngine,
    /// The current selection (shared with the UI view).
    pub selection: Selection,
    /// The interactive file explorer (`Mode::FileExplorer`), if open.
    pub explorer: Option<FileExplorer>,
    /// The live project grep (`Mode::LiveGrep`), if open.
    pub grep: Option<LiveGrep>,
}

#[derive(Debug, Clone, Default)]
pub struct SessionOutcome {
    /// Whether the application should quit.
    pub quit: bool,
    /// Text to write to the system clipboard ("`+`"/"`*" registers).
    pub clipboard_write: Option<String>,
    /// Whether the view should redraw.
    pub needs_redraw: bool,
}

impl EditorSession {
    pub fn new(workspace: Workspace) -> Self {
        // Eagerly initialize the file explorer whenever a workspace root exists
        // so the sidebar is never left with `explorer: None` while open.
        let explorer = workspace.root_dir.as_deref().map(FileExplorer::new);
        Self {
            selection: Selection::caret(Position::origin()),
            workspace,
            vim: VimEngine::new(),
            explorer,
            grep: None,
        }
    }

    /// Process a single key input, returning a `SessionOutcome` describing the
    /// tiny UI-level side effects.
    pub fn handle_key(&mut self, key: KeyInput) -> SessionOutcome {
        let mut outcome = SessionOutcome::default();
        let is_recording = self.vim.recording_macro.is_some();

        // --- Global tab-switching keys (work in every mode) ---
        if let KeyInput::Alt(d) = key
            && d.is_ascii_digit()
            && d != '0'
        {
            let idx = d.to_digit(10).unwrap() as usize - 1; // 1-based → 0-based
            self.execute_commands(vec![EditorCommand::SwitchBuffer(idx)], &mut outcome);
            return outcome;
        }
        match key {
            KeyInput::Ctrl('w') => {
                self.execute_commands(vec![EditorCommand::CloseBuffer], &mut outcome);
                return outcome;
            }
            KeyInput::Char(_)
            | KeyInput::Ctrl(_)
            | KeyInput::Esc
            | KeyInput::Enter
            | KeyInput::Backspace
            | KeyInput::Delete
            | KeyInput::Tab
            | KeyInput::Up
            | KeyInput::Down
            | KeyInput::Left
            | KeyInput::Right
            | KeyInput::Home
            | KeyInput::End
            | KeyInput::PageUp
            | KeyInput::PageDown
            | KeyInput::F(_)
            | KeyInput::Alt(_)
            | KeyInput::Space => {}
        }

        let cmds = if self.vim.mode == Mode::FileExplorer {
            handle_explorer_key(
                &mut self.workspace,
                self.explorer.as_mut().expect("explorer open"),
                &key,
            )
            .unwrap_or_default()
        } else if self.vim.mode == Mode::LiveGrep {
            self.handle_grep_key(&key)
        } else if self.vim.mode == Mode::FilePicker {
            self.handle_file_picker_key(&key)
        } else {
            self.vim.process_key(key.clone())
        };

        self.execute_commands(cmds, &mut outcome);

        // Clipboard sync: when the unnamed register was (re)written, expose the
        // text so the UI layer can write it to the OS clipboard. The black-hole
        // register `"_` stores into a named register, leaving `self.register`
        // untouched, so it never triggers clipboard_write.
        if self.vim.pending_register.is_none() && !self.vim.register.text.is_empty() {
            outcome.clipboard_write = Some(self.vim.register.text.clone());
        }

        if is_recording && self.vim.recording_macro.is_some() {
            self.vim.macro_buffer.push(key);
        }

        outcome.needs_redraw = true;
        self.vim.macro_depth = 0;
        outcome
    }

    /// Handle one key press while the live-grep modal is focused.
    fn handle_grep_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let grep = self.grep.as_mut().expect("grep open");
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                vec![EditorCommand::SetMode(Mode::Normal)]
            }
            KeyInput::Enter => {
                if let Some(m) = grep.selected_match() {
                    return vec![
                        EditorCommand::OpenFile(m.path.clone()),
                        EditorCommand::MoveCursorTo(Position {
                            line: m.line_num,
                            col: m.col,
                        }),
                        EditorCommand::SetMode(Mode::Normal),
                    ];
                }
                Vec::new()
            }
            KeyInput::Ctrl('j') | KeyInput::Down => {
                grep.navigate(1);
                Vec::new()
            }
            KeyInput::Ctrl('k') | KeyInput::Up => {
                grep.navigate(-1);
                Vec::new()
            }
            KeyInput::Backspace => {
                grep.query.pop();
                grep.search();
                Vec::new()
            }
            KeyInput::Char(c) => {
                grep.query.push(*c);
                grep.search();
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Handle one key press while the fuzzy file picker is focused.
    fn handle_file_picker_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                vec![EditorCommand::SetMode(Mode::Normal)]
            }
            KeyInput::Enter => {
                let query = self.vim.command_buf.clone();
                if let Some(path) =
                    crate::workspace_search::find_fuzzy_file(&self.workspace, &query)
                {
                    vec![
                        EditorCommand::OpenFile(path),
                        EditorCommand::SetMode(Mode::Normal),
                    ]
                } else {
                    vec![EditorCommand::SetMode(Mode::Normal)]
                }
            }
            KeyInput::Backspace => {
                self.vim.command_buf.pop();
                Vec::new()
            }
            KeyInput::Char(c) => {
                self.vim.command_buf.push(*c);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }
}
