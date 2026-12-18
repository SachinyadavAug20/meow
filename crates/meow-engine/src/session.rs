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
    /// Theme id requested via `:theme` (empty string = open Theme Picker).
    pub theme_request: Option<String>,
    /// Reload global + workspace config from disk (`:config reload`).
    pub config_reload: bool,
    /// Open the global user config in a tab (`:config`).
    pub config_open_global: bool,
    /// Initialize + open the workspace config (`:meow init` / `:config local`).
    pub config_open_local: bool,
    /// A buffer was just saved to disk; refresh derived state (git badges).
    pub saved: bool,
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
    pub fn handle_key(&mut self, mut key: KeyInput) -> SessionOutcome {
        let mut outcome = SessionOutcome::default();
        // Sync workspace settings to the vim engine.
        self.vim.autopairs = self.workspace.autopairs;
        let is_recording = self.vim.recording_macro.is_some();

        // `Space` is the <Leader> key in Normal/Visual/VisualLine mode, but in
        // every character-input mode (Insert/Replace/Command/Search/Picker/
        // LiveGrep) it must insert a literal space character. `to_key_input()`
        // maps the spacebar to `KeyInput::Space`, which only the Normal-mode
        // leader handling understands, so normalize it here before dispatch.
        if matches!(
            self.vim.mode,
            Mode::Insert
                | Mode::Replace
                | Mode::Command
                | Mode::Search { .. }
                | Mode::FilePicker
                | Mode::LiveGrep
        ) && key == KeyInput::Space
        {
            key = KeyInput::Char(' ');
        }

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

        // --- Auto-pairs in Insert mode (buffer access needed) ---
        if self.vim.mode == Mode::Insert
            && self.workspace.autopairs
            && let Some(cmds) = self.handle_insert_autopairs(&key)
        {
            self.execute_commands(cmds, &mut outcome);
            outcome.needs_redraw = true;
            return outcome;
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
        } else if self.vim.mode == Mode::Replace {
            self.handle_replace_key(&key)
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

    /// Handle one key press in Replace mode.
    ///
    /// Typing overwrites characters in place (appending past EOL). `<BS>`
    /// restores the exact original overwritten character. `<Esc>` commits the
    /// Replace session as a single atomic undo step.
    fn handle_replace_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        let buf = match self.workspace.active_buffer_mut() {
            Some(b) => b,
            None => return cmds,
        };
        let pos = buf.cursor_position();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                // Commit the replace session as one atomic undo step.
                buf.end_insert_session();
                cmds.push(EditorCommand::SetMode(Mode::Normal));
                self.vim.mode = Mode::Normal;
            }
            KeyInput::Backspace => {
                if self.vim.replace_pos > 0 {
                    self.vim.replace_pos -= 1;
                    let orig_ch = self
                        .vim
                        .replace_original
                        .chars()
                        .nth(self.vim.replace_pos)
                        .unwrap_or('\0');
                    // Restore the original character at cursor-1.
                    let char_idx = buf.pos_to_char(pos);
                    if char_idx > 0 {
                        buf.delete_range(char_idx - 1, char_idx);
                        let insert_pos = buf.char_to_pos(char_idx - 1);
                        buf.insert_str(insert_pos, &orig_ch.to_string());
                        buf.set_cursor_position(insert_pos);
                    }
                }
            }
            KeyInput::Char(c) => {
                let char_idx = buf.pos_to_char_inclusive(pos);
                let line_len = buf.line_len(pos.line).unwrap_or(0);
                if char_idx < line_len {
                    // Overwrite the character at cursor.
                    buf.delete_range(char_idx, char_idx + 1);
                    buf.insert_str(
                        Position {
                            line: pos.line,
                            col: pos.col,
                        },
                        &c.to_string(),
                    );
                } else {
                    // Append past end of line.
                    buf.insert_str(pos, &c.to_string());
                }
                self.vim.replace_pos += 1;
            }
            _ => {}
        }

        cmds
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
                // Reset selection to top when the filter changes.
                self.vim.file_picker_selected = 0;
                Vec::new()
            }
            KeyInput::Down | KeyInput::Ctrl('j') => {
                let count = self.vim.command_buf.chars().count();
                let _ = count;
                // Clamp selection within the visible match list (14 rows).
                self.vim.file_picker_selected =
                    self.vim.file_picker_selected.saturating_add(1).min(13);
                Vec::new()
            }
            KeyInput::Up | KeyInput::Ctrl('k') => {
                self.vim.file_picker_selected = self.vim.file_picker_selected.saturating_sub(1);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }
}
