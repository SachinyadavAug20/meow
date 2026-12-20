//! Context-aware quit / close state machine for `:q`, `:q!`, `:wq`, `:x`,
//! `ZZ`, `ZQ`, `:qa`, `:qa!`, `:wqa`, `:xa`, `:bd`, `:bd!`, `:tabclose`,
//! `:tabonly`, `:only`, `:wa`, `:e`, `:e!`, and `Ctrl+Q`.
//!
//! Priority rules (highest first):
//! 1. If a modal / overlay / find widget is open, close ONLY that modal.
//! 2. If the Explorer sidebar is focused, close ONLY the explorer.
//! 3. If file tabs are open: `:q` closes ONLY the active tab (dialog if dirty).
//!    `:q!` / `ZQ` force-close. `:wq` / `:x` / `ZZ` save then close.
//!    Closing the last tab transitions to Home Screen.
//! 4. Home Screen (no tabs): `:q` / `:q!` / `ZZ` / `ZQ` exit the app.
//! 5. `:qa` / `Ctrl+Q`: if any tab is dirty, open dialog; else exit app.
//!    `:qa!` exits immediately. `:wqa` / `:xa` save all dirty tabs and exit.
use crate::session::EditorSession;
use crate::session::SessionOutcome;
use crate::session_dialog::{PendingAction, btn};
use meow_core::{BufferId, Mode};
use std::path::PathBuf;

/// Outcome of resolving a quit / close request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitOutcome {
    /// Close only the active context (tab / explorer); do not exit the app.
    CloseContext,
    /// Close the Explorer sidebar specifically; return focus to the editor
    /// (or Home Screen if no tabs).
    CloseExplorer,
    /// Open a confirmation dialog (dialog state already set on the session).
    /// The UI layer should render it; no tab is closed and the app does not
    /// exit yet.
    OpenDialog,
    /// Do nothing; a status message has already been set.
    Ignore,
    /// Exit the application.
    ExitApp,
}
impl EditorSession {
    /// Resolve a `:q` / `:q!` / `ZZ` / `ZQ` request for the active tab.
    ///
    /// `force` is `true` for `:q!`, `ZQ` — force-close even if dirty.
    pub fn resolve_quit(&mut self, force: bool) -> QuitOutcome {
        // Rule 2: Explorer sidebar focused → close ONLY the explorer.
        if self.vim.mode == Mode::FileExplorer {
            return QuitOutcome::CloseExplorer;
        }

        // Rule 3: File tabs are open.
        let has_tabs = !self.workspace.buffers.is_empty();
        if has_tabs {
            let active_dirty = self.workspace.active_buffer().is_some_and(|b| b.dirty);
            if force {
                // `:q!` / `ZQ` force-close ONLY the active tab.
                return QuitOutcome::CloseContext;
            }
            // `:q` on a dirty tab opens the unsaved-changes dialog instead of
            // refusing outright.
            if let Some(buf) = self.workspace.active_buffer()
                && active_dirty
            {
                let id = buf.id;
                let filename = buf.title().to_string();
                let rel_path = buf.path.as_ref().and_then(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|s| s.to_string())
                });
                self.dialog_state.dialog =
                    Some(crate::session_dialog::ConfirmDialog::UnsavedSingle {
                        buffer_id: id,
                        filename,
                        rel_path,
                        pending: PendingAction::CloseTab(id),
                        focused_btn: btn::SAVE,
                    });
                return QuitOutcome::OpenDialog;
            }
            // `:q` on a clean tab closes ONLY that tab.
            return QuitOutcome::CloseContext;
        }

        // Rule 4: Home Screen (no tabs, explorer not focused) → exit app.
        QuitOutcome::ExitApp
    }

    /// Resolve a `:qa` / `Ctrl+Q` request (quit all tabs).
    ///
    /// `force` is `true` for `:qa!` / `Ctrl+Q` — exit immediately, discarding
    /// all unsaved changes.
    pub fn resolve_quit_all(&mut self, force: bool) -> QuitOutcome {
        let dirty: Vec<usize> = self
            .workspace
            .buffers
            .iter()
            .enumerate()
            .filter(|(_, b)| b.dirty)
            .map(|(i, _)| i)
            .collect();
        // Rule 5: `:qa` / `Ctrl+Q`.
        if !force && !dirty.is_empty() {
            let pending = PendingAction::QuitApp;
            if dirty.len() == 1 {
                let idx = dirty[0];
                let buf = &self.workspace.buffers[idx];
                let id = buf.id;
                let filename = buf.title().to_string();
                let rel_path = buf
                    .path
                    .as_ref()
                    .and_then(|p| p.file_name().and_then(|n| n.to_str().map(|s| s.to_owned())));
                self.dialog_state.dialog =
                    Some(crate::session_dialog::ConfirmDialog::UnsavedSingle {
                        buffer_id: id,
                        filename,
                        rel_path,
                        pending,
                        focused_btn: btn::SAVE,
                    });
            } else {
                let buffers: Vec<(BufferId, String, Option<String>)> = dirty
                    .iter()
                    .map(|&i| {
                        let b = &self.workspace.buffers[i];
                        let rel = b.path.as_ref().and_then(|p| {
                            p.file_name().and_then(|n| n.to_str().map(|s| s.to_owned()))
                        });
                        (b.id, b.title().to_string(), rel)
                    })
                    .collect();
                self.dialog_state.dialog =
                    Some(crate::session_dialog::ConfirmDialog::UnsavedMulti {
                        buffers,
                        pending,
                        focused_btn: btn::SAVE,
                    });
            }
            return QuitOutcome::OpenDialog;
        }
        // All tabs clean (or forced) → exit app.
        QuitOutcome::ExitApp
    }

    /// Resolve a `:wqa` / `:xa` request (save all and quit).
    pub fn resolve_quit_all_save(&mut self) -> QuitOutcome {
        // Save all dirty named tabs first.
        let dirty_count = self.workspace.buffers.iter().filter(|b| b.dirty).count();
        for buf in self.workspace.buffers.iter_mut() {
            if buf.dirty {
                // Unnamed scratch buffer (no path) cannot be saved via :wqa.
                if buf.path.is_none() {
                    self.workspace
                        .set_status("Unnamed buffer has unsaved changes (use :w <path> or :qa!)");
                    return QuitOutcome::Ignore;
                }
                let _ = buf.save();
            }
        }
        if dirty_count > 0 {
            self.workspace
                .set_status(format!("Saved {} file(s)", dirty_count));
        } else {
            self.workspace.set_status("No modified files".to_string());
        }
        QuitOutcome::ExitApp
    }

    /// Execute a `:q` / `:q!` / `ZZ` / `ZQ` command.
    pub fn execute_quit(&mut self, force: bool, outcome: &mut SessionOutcome) {
        match self.resolve_quit(force) {
            QuitOutcome::CloseContext => {
                self.workspace.close_active_buffer();
            }
            QuitOutcome::CloseExplorer => {
                self.workspace.sidebar_open = false;
                if self.workspace.buffers.is_empty() {
                    self.workspace.home_screen = true;
                    self.vim.mode = Mode::Normal;
                } else {
                    self.vim.mode = Mode::Normal;
                }
            }
            QuitOutcome::OpenDialog => {
                // Dialog state was set by resolve_quit; the UI layer renders it.
            }
            QuitOutcome::Ignore => {}
            QuitOutcome::ExitApp => outcome.quit = true,
        }
    }

    /// Execute a `:bd!` / `CloseTabForce` command.
    pub fn execute_close_tab_force(&mut self, outcome: &mut SessionOutcome) {
        self.workspace.close_active_buffer();
        outcome.needs_redraw = true;
    }

    /// Execute a `:qa` / `Ctrl+Q` command.
    pub fn execute_quit_all(&mut self, force: bool, outcome: &mut SessionOutcome) {
        match self.resolve_quit_all(force) {
            QuitOutcome::ExitApp => outcome.quit = true,
            QuitOutcome::Ignore => {}
            _ => {}
        }
    }

    /// Execute a `:wqa` / `:xa` command.
    pub(crate) fn execute_quit_all_save(&mut self, outcome: &mut SessionOutcome) {
        match self.resolve_quit_all_save() {
            QuitOutcome::ExitApp => outcome.quit = true,
            QuitOutcome::Ignore => {}
            _ => {}
        }
    }

    /// Execute a `:tabonly` / `:only` command.
    pub fn execute_close_other_tabs(&mut self, outcome: &mut SessionOutcome) {
        let active_idx = self.workspace.active_buffer;
        let dirty_others: Vec<usize> = (0..self.workspace.buffers.len())
            .filter(|&i| i != active_idx && self.workspace.buffers[i].dirty)
            .collect();
        if !dirty_others.is_empty() {
            let pending = PendingAction::CloseOtherTabs(self.workspace.buffers[active_idx].id);
            let buffers: Vec<(BufferId, String, Option<String>)> = dirty_others
                .iter()
                .map(|&i| {
                    let b = &self.workspace.buffers[i];
                    let rel = b
                        .path
                        .as_ref()
                        .and_then(|p| p.file_name().and_then(|n| n.to_str().map(|s| s.to_owned())));
                    (b.id, b.title().to_string(), rel)
                })
                .collect();
            self.dialog_state.dialog = Some(crate::session_dialog::ConfirmDialog::UnsavedMulti {
                buffers,
                pending,
                focused_btn: btn::SAVE,
            });
            outcome.needs_redraw = true;
            return;
        }
        let mut closed_any = false;
        for i in (0..self.workspace.buffers.len()).rev() {
            if i == active_idx {
                continue;
            }
            self.workspace.buffers.remove(i);
            closed_any = true;
        }
        if closed_any {
            if self.workspace.active_buffer >= self.workspace.buffers.len() {
                self.workspace.active_buffer = self.workspace.buffers.len().saturating_sub(1);
            }
            self.workspace
                .set_status(format!("Closed {} tab(s)", closed_any));
        }
        outcome.needs_redraw = true;
    }

    /// Execute an `:e` / `:e!` command.
    pub(crate) fn execute_reload_file(&mut self, force: bool, _outcome: &mut SessionOutcome) {
        let Some(buf) = self.workspace.active_buffer() else {
            return;
        };
        if !force && buf.dirty {
            self.workspace
                .set_status("No write since last change (use :e! to force reload)");
            return;
        }
        if let Some(path) = buf.path.clone() {
            match meow_core::Buffer::from_file(&path) {
                Ok(new_buf) => {
                    if let Some(cur) = self.workspace.active_buffer_mut() {
                        *cur = new_buf;
                    }
                }
                Err(e) => self
                    .workspace
                    .set_status(format!("Failed to reload {}: {e}", path.display())),
            }
        }
    }

    /// Execute a `:w <path>` / `:saveas <path>` command.
    pub(crate) fn execute_write_to_path(&mut self, path: PathBuf, _outcome: &mut SessionOutcome) {
        let Some(buf) = self.workspace.active_buffer_mut() else {
            return;
        };
        match buf.save_as(path.clone()) {
            Ok(()) => {
                self.workspace
                    .set_status(format!("Wrote {}", path.display()));
                self.workspace.build_file_tree();
            }
            Err(e) => self
                .workspace
                .set_status(format!("Failed to write {}: {e}", path.display())),
        }
    }
}
