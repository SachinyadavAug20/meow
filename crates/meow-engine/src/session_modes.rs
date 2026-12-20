//! Mode-specific key handlers for [`EditorSession`]: Replace mode and the
//! fuzzy file picker. Split out of `session.rs` so both files stay well
//! under the 300 LOC hard cap.
//!
//! Both handlers return `EditorCommand`s; `session.rs` feeds them to
//! `execute_commands` exactly as before the split.

use meow_core::{EditorCommand, KeyInput, Mode, Position, Selection};

use crate::explorer::FileExplorer;
use crate::grep::LiveGrep;
use crate::session::EditorSession;
use crate::session::SessionOutcome;

impl EditorSession {
    /// Handle one key press in Replace mode.
    ///
    /// Typing overwrites characters in place (appending past EOL). `<BS>`
    /// restores the exact original overwritten character. `<Esc>` commits the
    /// Replace session as a single atomic undo step.
    pub(crate) fn handle_replace_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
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
                self.vim.dot_end_insert();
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
    ///
    /// `Enter` opens the exact highlighted row: `file_picker_selected` indexes
    /// the same directory-free list the picker renders
    /// ([`crate::workspace_search::fuzzy_match_files`]), so the row on
    /// screen and the file that opens can never disagree.
    pub(crate) fn handle_file_picker_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                vec![EditorCommand::SetMode(Mode::Normal)]
            }
            KeyInput::Enter => {
                let query = self.vim.command_buf.clone();
                let matches = crate::workspace_search::fuzzy_match_files(&self.workspace, &query);
                match matches
                    .get(self.vim.file_picker_selected)
                    .or_else(|| matches.first())
                {
                    Some(path) => vec![
                        EditorCommand::OpenFile(path.clone()),
                        EditorCommand::SetMode(Mode::Normal),
                    ],
                    None => vec![EditorCommand::SetMode(Mode::Normal)],
                }
            }
            KeyInput::Backspace => {
                self.vim.command_buf.pop();
                // Reset selection to top when the filter changes.
                self.vim.file_picker_selected = 0;
                Vec::new()
            }
            KeyInput::Char(c) => {
                self.vim.command_buf.push(*c);
                // Reset selection to top when the filter changes.
                self.vim.file_picker_selected = 0;
                Vec::new()
            }
            KeyInput::Down | KeyInput::Ctrl('j') => {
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

    /// Handle `SetMode` command dispatch.
    ///
    /// Changes the Vim mode and performs all associated side effects:
    /// undo transaction boundaries, cursor clamping, search origin tracking,
    /// and visual selection initialization.
    pub(crate) fn handle_set_mode(&mut self, mode: Mode, _outcome: &mut SessionOutcome) {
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
            // Neovim: Esc from Insert steps cursor left 1 col,
            // clamped to last char on non-empty lines, 0 on empty.
            // Step back *before* committing the insert transaction so the
            // transaction's `cursor_after` reflects the post-stepback position
            // (matching nvim's redo cursor).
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
            buf.end_insert_session();
            // Finalize dot recording: capture the insert text that
            // followed the change operator as one `LastChange`.
            self.vim.dot_end_insert();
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
        }
    }
}
