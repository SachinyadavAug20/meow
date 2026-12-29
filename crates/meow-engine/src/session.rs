use crate::completion_state::CompletionState;
use crate::explorer::FileExplorer;
use crate::explorer_cmd::handle_explorer_key;
use crate::grep::LiveGrep;
use crate::lsp_state::LspState;
use crate::session_dialog::DialogState;
use crate::session_viewport::ensure_cursor_visible_with_scrolloff;
use crate::vim::VimEngine;
use crate::workspace::Workspace;
use meow_core::{EditorCommand, KeyInput, Mode, Position, Selection};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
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
    /// Multi-cursor state (`Ctrl+D`, `Ctrl+Shift+L`, `Alt+Click`). `None`
    /// means a single primary cursor.
    pub multi_cursor: Option<meow_core::multi_cursor::MultiCursor>,
    /// Open confirmation dialog (unsaved changes, save-as, external
    /// conflict). `None` when no dialog is open.
    pub dialog_state: DialogState,
    /// Pure LSP state: diagnostics, hover card, jumplist, active servers.
    pub lsp_state: LspState,
    /// Pure IntelliSense state: completion popup, signature help, rename.
    pub completion_state: crate::completion_state::CompletionState,
    /// Shared dirty flag for the OS window-close handler (meow-ui). `true`
    /// when any buffer has unsaved changes.
    pub dirty_flag: Arc<AtomicBool>,
    /// Set by the OS window-close handler when close is blocked while dirty;
    /// observed by `EditorView::render()` to open the QuitApp dialog on the
    /// next frame.
    pub close_blocked_flag: Arc<AtomicBool>,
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
            multi_cursor: None,
            dialog_state: DialogState::default(),
            lsp_state: LspState::default(),
            completion_state: CompletionState::default(),
            dirty_flag: Arc::new(AtomicBool::new(false)),
            close_blocked_flag: Arc::new(AtomicBool::new(false)),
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
            KeyInput::Ctrl(' ') => {
                // Ctrl+Space -> trigger completion at the cursor.
                self.execute_commands(vec![EditorCommand::CompleteNext], &mut outcome);
                return outcome;
            }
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

        // --- Completion popup navigation (Insert mode only) ---
        if self.vim.mode == Mode::Insert && self.completion_state.completion.visible {
            match key {
                KeyInput::Ctrl('n') | KeyInput::Down => {
                    self.execute_commands(vec![EditorCommand::CompleteNext], &mut outcome);
                    return outcome;
                }
                KeyInput::Ctrl('p') | KeyInput::Up => {
                    self.execute_commands(vec![EditorCommand::CompletePrev], &mut outcome);
                    return outcome;
                }
                KeyInput::Tab | KeyInput::Enter => {
                    self.execute_commands(vec![EditorCommand::CompleteAccept], &mut outcome);
                    return outcome;
                }
                KeyInput::Esc => {
                    self.execute_commands(vec![EditorCommand::CompleteDismiss], &mut outcome);
                    return outcome;
                }
                _ => {}
            }
        }

        let cmds = if self.vim.mode == Mode::FileExplorer {
            let Some(explorer) = self.explorer.as_mut() else {
                return outcome;
            };
            handle_explorer_key(&mut self.workspace, explorer, &key).unwrap_or_default()
        } else if self.vim.mode == Mode::LiveGrep {
            let Some(grep) = self.grep.as_mut() else {
                return outcome;
            };
            Self::handle_grep_key_with(grep, &key)
        } else if self.vim.mode == Mode::FilePicker {
            self.handle_file_picker_key(&key)
        } else if self.vim.mode == Mode::Replace {
            self.handle_replace_key(&key)
        } else {
            // Multi-cursor gestures (Ctrl+D, Ctrl+Shift+L, Alt+Click is
            // handled in the UI layer) in Normal/Visual mode; otherwise
            // delegate to the Vim engine.
            if matches!(self.vim.mode, Mode::Normal | Mode::Visual) {
                if let Some(cmds) = Self::handle_multi_cursor_key(self, &key) {
                    cmds
                } else {
                    self.vim.process_key(key.clone())
                }
            } else {
                self.vim.process_key(key.clone())
            }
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

    /// Apply scrolloff auto-follow: ensure the cursor stays at least `scrolloff`
    /// lines from the top/bottom edge of the viewport. Does nothing if an
    /// explicit ViewportScroll command set `viewport_scroll_dirty`.
    pub fn apply_scrolloff_auto_follow(&mut self) {
        let _ = ensure_cursor_visible_with_scrolloff(&mut self.workspace, &mut self.vim);
    }

    /// Move the cursor to the next/previous diagnostic on the active buffer's
    /// path and set a status message. Returns true if a jump occurred.
    pub(crate) fn lsp_jump_to_diagnostic(&mut self, next: bool) -> bool {
        let Some(buf) = self.workspace.active_buffer_mut() else {
            return false;
        };
        let Some(path) = buf.path.as_ref() else {
            return false;
        };
        let pos = buf.cursor_position();
        let target = if next {
            self.lsp_state.next_diagnostic(path, pos.line, pos.col)
        } else {
            self.lsp_state.prev_diagnostic(path, pos.line, pos.col)
        };
        let Some((line, col)) = target else {
            return false;
        };
        buf.set_cursor_position(meow_core::Position { line, col });
        self.workspace
            .set_status(format!("Diagnostic at line {}", line + 1));
        true
    }

    /// Handle one key press while the live-grep modal is focused.
    fn handle_grep_key_with(grep: &mut LiveGrep, key: &KeyInput) -> Vec<EditorCommand> {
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
}
