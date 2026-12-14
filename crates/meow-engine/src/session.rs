use meow_core::{EditorCommand, KeyInput, Mode, Position, Selection};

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
        }
    }

    /// Process a single key input, returning a `SessionOutcome` describing the
    /// tiny UI-level side effects.
    pub fn handle_key(&mut self, key: KeyInput) -> SessionOutcome {
        let mut outcome = SessionOutcome::default();

        // If a macro is being recorded, buffer every raw key (except the
        // closing `q` which stops recording) before dispatching.
        let is_recording = self.vim.recording_macro.is_some();

        let cmds = self.vim.process_key(key.clone());

        self.execute_commands(cmds, &mut outcome);

        if is_recording && self.vim.recording_macro.is_some() {
            self.vim.macro_buffer.push(key);
        }

        outcome.needs_redraw = true;
        // Reset replay depth for the next top-level key press.
        self.vim.macro_depth = 0;
        outcome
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
                    self.vim.mode = mode;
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
    }
}
