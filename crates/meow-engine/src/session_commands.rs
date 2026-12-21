use super::session::EditorSession;
use crate::lsp_jumplist::{JumpEntry, LspPendingAction};
use crate::session::SessionOutcome;
use crate::workspace::Workspace;
use meow_core::{EditorCommand, Mode, Selection};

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
                    self.execute_quit(force, outcome);
                }
                EditorCommand::CloseTabForce => {
                    self.execute_close_tab_force(outcome);
                }
                EditorCommand::QuitAll { force } => {
                    self.execute_quit_all(force, outcome);
                }
                EditorCommand::QuitAllSave => {
                    self.execute_quit_all_save(outcome);
                }
                EditorCommand::CloseOtherTabs => {
                    self.execute_close_other_tabs(outcome);
                }
                EditorCommand::ReloadFile { force } => {
                    self.execute_reload_file(force, outcome);
                }
                EditorCommand::WriteToPath(path) => {
                    self.execute_write_to_path(path, outcome);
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
                    self.handle_set_mode(mode, outcome);
                }
                EditorCommand::ClearSearch => {
                    self.vim.last_search = None;
                    self.workspace.hlsearch = false;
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
                EditorCommand::GotoDefinition => {
                    // Push the current position onto the path-aware LSP
                    // jumplist so `Ctrl+o` can return here, then tell the UI
                    // layer to resolve the definition target via meow-lsp.
                    if let Some(buf) = self.workspace.active_buffer() {
                        let pos = buf.cursor_position();
                        let path = buf.path.clone().unwrap_or_default();
                        self.lsp_state.jumplist.push(JumpEntry {
                            path,
                            line: pos.line,
                            col: pos.col,
                        });
                        self.lsp_state.pending_lsp_action = Some(LspPendingAction::GoToDefinition);
                    }
                }
                EditorCommand::RequestHover => {
                    self.lsp_state.pending_lsp_action = Some(LspPendingAction::RequestHover);
                }
                EditorCommand::NextDiagnostic => {
                    self.lsp_jump_to_diagnostic(true);
                }
                EditorCommand::PrevDiagnostic => {
                    self.lsp_jump_to_diagnostic(false);
                }
                EditorCommand::SymbolRename => {
                    // `grn` → open inline rename prompt via pending LSP action.
                    self.lsp_state.pending_lsp_action = Some(LspPendingAction::SymbolRename);
                }
                EditorCommand::FormatDocument => {
                    // `:Format` → request document formatting via LSP.
                    self.lsp_state.pending_lsp_action = Some(LspPendingAction::FormatDocument);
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
