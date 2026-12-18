use super::session::EditorSession;
use crate::explorer::FileExplorer;
use crate::grep::LiveGrep;
use crate::session::SessionOutcome;
use crate::workspace::Workspace;
use meow_core::{EditorCommand, Mode, Position, Selection};

impl EditorSession {
    /// Execute a list of editor commands, updating workspace, vim state, and
    /// the shared selection.
    pub(crate) fn execute_commands(
        &mut self,
        cmds: Vec<EditorCommand>,
        outcome: &mut SessionOutcome,
    ) {
        for cmd in cmds {
            // Insert-mode-only commands handled via workspace_insert_commands.
            if matches!(
                cmd,
                EditorCommand::InsertNewline
                    | EditorCommand::InsertNewlineAutoIndent
                    | EditorCommand::DeleteWordBackward
                    | EditorCommand::DeleteToLineStart
                    | EditorCommand::IndentLine
                    | EditorCommand::DedentLine
            ) {
                if let Some(pos) = self.apply_insert_command(&cmd)
                    && !matches!(self.vim.mode, Mode::Visual | Mode::VisualLine)
                {
                    self.selection = Selection::caret(pos);
                }
                continue;
            }
            // Viewport scroll commands handled via session_viewport.
            if matches!(cmd, EditorCommand::ViewportScroll(_)) {
                if let Some(pos) = self.apply_viewport_command(&cmd)
                    && !matches!(self.vim.mode, Mode::Visual | Mode::VisualLine)
                {
                    self.selection = Selection::caret(pos);
                }
                continue;
            }
            match cmd {
                EditorCommand::Quit { force } => {
                    // Refuse to quit if the active buffer is dirty (unless forced).
                    if !force
                        && let Some(buf) = self.workspace.active_buffer()
                        && buf.dirty
                    {
                        self.workspace
                            .set_status("No write since last change (use :q! to override)");
                        break;
                    }
                    outcome.quit = true;
                }
                EditorCommand::SaveBuffer => {
                    self.apply_save_buffer(outcome);
                }
                EditorCommand::SaveBufferAs(path) => {
                    self.apply_save_buffer_as(path, outcome);
                }
                EditorCommand::OpenFile(path) => {
                    self.workspace.open_file(&path);
                }
                EditorCommand::CloseBuffer => {
                    // Respect the dirty-buffer guard.
                    if let Some(buf) = self.workspace.active_buffer()
                        && buf.dirty
                    {
                        self.workspace
                            .set_status("No write since last change (use :q! to override)");
                        break;
                    }
                    self.workspace.close_active_buffer();
                }
                EditorCommand::SwitchBuffer(idx) => {
                    self.workspace.switch_buffer(idx);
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
                EditorCommand::SetWrap(enabled) => {
                    self.workspace.wrap = enabled;
                }
                EditorCommand::ToggleWrap => {
                    self.workspace.wrap = !self.workspace.wrap;
                }
                EditorCommand::SetMinimap(enabled) => {
                    self.workspace.minimap = enabled;
                }
                EditorCommand::BeginUndoTransaction => {
                    if let Some(buf) = self.workspace.active_buffer_mut() {
                        buf.begin_transaction();
                    }
                }
                EditorCommand::EndUndoTransaction => {
                    if let Some(buf) = self.workspace.active_buffer_mut() {
                        buf.commit_transaction();
                    }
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
                    let was_visual = matches!(self.vim.mode, Mode::Visual | Mode::VisualLine);
                    self.vim.mode = mode;
                    if matches!(mode, Mode::Search { .. })
                        && let Some(buf) = self.workspace.active_buffer()
                    {
                        self.vim.search_origin = buf.cursor_position();
                    }
                    // Group an entire insert-mode session into a single undo step.
                    // `BeginUndoTransaction` (emitted before insert entry by the
                    // Vim engine) starts the transaction; `end_insert_session`
                    // below commits it on exit to Normal mode.
                    if was_input
                        && matches!(mode, Mode::Normal)
                        && let Some(buf) = self.workspace.active_buffer_mut()
                    {
                        buf.end_insert_session();
                        // Finalize dot recording: capture the insert text that
                        // followed the change operator as one `LastChange`.
                        self.vim.dot_end_insert();
                        // Neovim: Esc from Insert steps cursor left 1 col,
                        // clamped to last char on non-empty lines, 0 on empty.
                        let pos = buf.cursor_position();
                        let line_len = buf.line_len(pos.line).unwrap_or(0);
                        let new_col = if line_len == 0 {
                            0
                        } else {
                            pos.col.saturating_sub(1).min(line_len.saturating_sub(1))
                        };
                        buf.set_cursor_position(Position {
                            line: pos.line,
                            col: new_col,
                        });
                    }
                    match mode {
                        Mode::FileExplorer => {
                            if let Some(root) = self.workspace.root_dir.as_deref() {
                                // Reuse the existing explorer so expanded folders,
                                // selection, and scroll position persist across toggles.
                                if self.explorer.is_none() {
                                    self.explorer = Some(FileExplorer::new(root));
                                }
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
                            // Keep the explorer state so expanded folders and
                            // selection persist when returning to the sidebar.
                        }
                        Mode::Normal if self.grep.is_some() => {
                            self.grep = None;
                        }
                        Mode::Replace => {
                            // Begin a Replace session: save the original text from
                            // the cursor to end of line so <BS> can restore it.
                            if let Some(buf) = self.workspace.active_buffer_mut() {
                                let pos = buf.cursor_position();
                                let line_str = buf.line_str(pos.line).unwrap_or_default();
                                let rest = line_str.get(pos.col..).unwrap_or("");
                                self.vim.replace_original = rest.to_string();
                                self.vim.replace_pos = 0;
                                buf.begin_insert_session();
                            }
                        }
                        _ => {}
                    }
                    if matches!(mode, Mode::Search { .. }) {
                        // Remember the cursor position so `<Esc>` can restore it.
                        if let Some(buf) = self.workspace.active_buffer() {
                            self.vim.search_origin = buf.cursor_position();
                        }
                    } else if mode == Mode::Visual {
                        // Start a charwise visual selection at the cursor so the
                        // current character highlights immediately.
                        if let Some(buf) = self.workspace.active_buffer() {
                            let pos = buf.cursor_position();
                            self.selection = Selection::caret(pos);
                            self.vim.visual_range = Some((pos.line, pos.line));
                        }
                    } else if mode == Mode::VisualLine {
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
                            self.vim.visual_range = Some((pos.line, end_line));
                        }
                    } else if mode == Mode::Normal {
                        // Clear the visual selection when leaving Visual/VisualLine.
                        if was_visual {
                            self.selection = Selection::caret(
                                self.workspace
                                    .active_buffer()
                                    .map(|b| b.cursor_position())
                                    .unwrap_or_default(),
                            );
                        }
                        if was_input {
                            self.workspace.clamp_cursor_to_normal();
                        }
                    }
                }
                EditorCommand::ClearSearch => {
                    self.vim.last_search = None;
                }
                EditorCommand::SetTheme(theme_id) => {
                    // The UI layer owns the theme; record the request so
                    // EditorView can apply it (and persist it) after this update.
                    outcome.theme_request = Some(theme_id);
                }
                EditorCommand::ConfigReload => {
                    outcome.config_reload = true;
                }
                EditorCommand::ConfigOpenGlobal => {
                    outcome.config_open_global = true;
                }
                EditorCommand::ConfigOpenLocal => {
                    outcome.config_open_local = true;
                }
                EditorCommand::StatusMessage(msg) => {
                    self.workspace.set_status(msg);
                }
                EditorCommand::SetSelection(sel) => {
                    self.selection = sel;
                }
                EditorCommand::SwapSelection => {
                    self.selection = Selection::new(self.selection.head, self.selection.anchor);
                }
                other => {
                    if let Some(pos) =
                        self.workspace
                            .apply_command(&mut self.vim, &mut self.selection, other)
                    {
                        // `apply_command` already updates `selection` for visual
                        // modes (MoveCursor/MoveCursorTo extend the head).
                        // Only reset to a caret for non-visual modes.
                        if !matches!(self.vim.mode, Mode::Visual | Mode::VisualLine) {
                            self.selection = Selection::caret(pos);
                        }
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
