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
        Self {
            selection: Selection::caret(Position::origin()),
            workspace,
            vim: VimEngine::new(),
            explorer: None,
            grep: None,
        }
    }

    /// Process a single key input, returning a `SessionOutcome` describing the
    /// tiny UI-level side effects.
    pub fn handle_key(&mut self, key: KeyInput) -> SessionOutcome {
        let mut outcome = SessionOutcome::default();
        let is_recording = self.vim.recording_macro.is_some();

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

    fn execute_commands(&mut self, cmds: Vec<EditorCommand>, outcome: &mut SessionOutcome) {
        for cmd in cmds {
            match cmd {
                EditorCommand::Quit => {
                    outcome.quit = true;
                }
                EditorCommand::SaveBuffer => {
                    let buf = match self.workspace.active_buffer_mut() {
                        Some(b) => b,
                        None => continue,
                    };
                    if let Err(e) = buf.save() {
                        self.workspace.set_status(format!("Save failed: {e}"));
                    } else {
                        self.workspace.set_status("Saved".to_string());
                    }
                }
                EditorCommand::SaveBufferAs(path) => {
                    let buf = match self.workspace.active_buffer_mut() {
                        Some(b) => b,
                        None => continue,
                    };
                    match buf.save_as(path) {
                        Ok(()) => self.workspace.set_status("Saved".to_string()),
                        Err(e) => self.workspace.set_status(format!("Save failed: {e}")),
                    }
                }
                EditorCommand::OpenFile(path) => {
                    self.workspace.open_file(&path);
                }
                EditorCommand::CloseBuffer => {
                    self.workspace.close_active_buffer();
                }
                EditorCommand::NextBuffer => {
                    self.workspace.next_buffer();
                }
                EditorCommand::PrevBuffer => {
                    self.workspace.prev_buffer();
                }
                EditorCommand::ToggleSidebar => {
                    self.workspace.toggle_sidebar();
                }
                EditorCommand::SetRelativeNumbers(enabled) => {
                    self.workspace.set_relative_numbers(enabled);
                }
                EditorCommand::Undo => {
                    if let Some(b) = self.workspace.active_buffer_mut() {
                        b.undo();
                    }
                }
                EditorCommand::Redo => {
                    if let Some(b) = self.workspace.active_buffer_mut() {
                        b.redo();
                    }
                }
                EditorCommand::SetMode(mode) => {
                    let was_input = matches!(self.vim.mode, Mode::Insert | Mode::Replace);
                    let was_explorer = self.vim.mode == Mode::FileExplorer;
                    self.vim.mode = mode;
                    // Group an entire insert-mode session into a single undo step.
                    if !was_input
                        && matches!(mode, Mode::Insert)
                        && let Some(buf) = self.workspace.active_buffer_mut()
                    {
                        buf.begin_insert_session();
                    }
                    if was_input
                        && matches!(mode, Mode::Normal)
                        && let Some(buf) = self.workspace.active_buffer_mut()
                    {
                        buf.end_insert_session();
                    }
                    match mode {
                        Mode::FileExplorer => {
                            if let Some(root) = self.workspace.root_dir.as_deref() {
                                self.explorer = Some(FileExplorer::new(root));
                                self.workspace.sidebar_open = true;
                            } else {
                                // No workspace root, so there is nothing to explore;
                                // stay in Normal mode.
                                self.vim.mode = Mode::Normal;
                            }
                        }
                        Mode::LiveGrep => {
                            self.grep = Some(LiveGrep::new(
                                self.workspace
                                    .root_dir
                                    .as_deref()
                                    .unwrap_or(std::path::Path::new("")),
                            ));
                        }
                        Mode::Normal if was_explorer => {
                            self.explorer = None;
                        }
                        Mode::Normal if self.grep.is_some() => {
                            self.grep = None;
                        }
                        _ => {}
                    }
                    if mode == Mode::VisualLine {
                        // Select the whole current line (linewise).
                        if let Some(buf) = self.workspace.active_buffer() {
                            let pos = buf.cursor_position();
                            let line_len = buf.line_len(pos.line).unwrap_or(0);
                            let end_line = pos.line.saturating_add(1);
                            let end_col = if end_line < buf.line_count() {
                                0
                            } else {
                                line_len
                            };
                            self.selection = Selection::new(
                                Position {
                                    line: pos.line,
                                    col: 0,
                                },
                                Position {
                                    line: end_line,
                                    col: end_col,
                                },
                            );
                        }
                    } else if was_input && mode == Mode::Normal {
                        self.workspace.clamp_cursor_to_normal();
                    }
                }
                EditorCommand::StatusMessage(msg) => {
                    self.workspace.set_status(msg);
                }
                EditorCommand::SetSelection(sel) => {
                    self.selection = sel;
                }
                other => {
                    if let Some(pos) =
                        self.workspace
                            .apply_command(&mut self.vim, &mut self.selection, other)
                    {
                        self.selection = Selection::caret(pos);
                    }
                }
            }
        }
        // Keep the Normal-mode cursor on a real character (never past end of line).
        if matches!(self.vim.mode, Mode::Normal)
            && let Some(buf) = self.workspace.active_buffer_mut()
        {
            Workspace::clamp_normal_cursor(buf);
        }
    }
}
