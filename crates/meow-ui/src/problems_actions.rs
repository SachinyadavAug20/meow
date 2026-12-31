//! "Fix with Luna" action for a Problems diagnostic.
//!
//! Jumps to the diagnostic, attaches a `Diag` + `Sel` (±15 lines) context
//! pill, opens the Luna dock in Controlled mode, pre-fills the composer, and
//! sends the message to Luna.

use crate::focus_stack::UiLayer;
use crate::runner_state::BottomDrawerTab;
use crate::toast::ToastKind;
use crate::view::EditorView;
use crate::view::view_lsp::{buffer_full_text, language_id_string};
use gpui::Context;
use meow_core::Position;
use meow_core::luna::ContextPill;
use meow_engine::lsp_state::LspServerStatus;
use meow_engine::luna::LunaMode;
use std::path::Path;

/// Number of buffer lines to capture around a diagnostic for the `Sel` pill.
const DIAG_SEL_RADIUS: usize = 15;

impl EditorView {
    /// Toggle the bottom drawer directly onto the Problems tab (status bar
    /// diagnostics click / `Ctrl+Shift+M`).
    pub(crate) fn toggle_problems_drawer(&mut self, cx: &mut Context<Self>) {
        if self.runner.open && self.runner.tab == BottomDrawerTab::Problems {
            self.runner.open = false;
            self.focus_stack.remove(UiLayer::ProblemsDrawer);
        } else {
            self.runner.open = true;
            self.runner.tab = BottomDrawerTab::Problems;
            self.runner.focused_input = false;
            self.focus_stack.push(UiLayer::ProblemsDrawer);
        }
        cx.notify();
    }

    /// Handle clicking the status-bar LSP indicator cell: report active server,
    /// restart a crashed server, or explain which server binary to install.
    pub(crate) fn handle_lsp_status_click(&mut self, cx: &mut Context<Self>) {
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let lang_id = language_id_string(buf.language);
        if lang_id.is_empty() {
            return;
        }
        let status = self.session.lsp_state.server_status(&lang_id);
        match status {
            Some(LspServerStatus::Ready) => {
                let server = self
                    .session
                    .lsp_state
                    .active_server(&lang_id)
                    .cloned()
                    .unwrap_or_else(|| "active".to_string());
                self.push_toast(
                    ToastKind::Info,
                    format!("LSP active: {server} ({lang_id})"),
                    cx,
                );
            }
            Some(LspServerStatus::Starting) => {
                self.push_toast(
                    ToastKind::Info,
                    format!("LSP server starting for {lang_id}…"),
                    cx,
                );
            }
            Some(LspServerStatus::Crashed) => {
                if let Some(path) = buf.path.clone() {
                    let text = buffer_full_text(buf);
                    let version = self.doc_versions.get(&path).copied().unwrap_or(0);
                    self.session.lsp_state.set_server_starting(lang_id.clone());
                    self.lsp.restart_document(&path, &lang_id, &text, version);
                    self.push_toast(
                        ToastKind::Info,
                        format!("Restarting LSP server for {lang_id}…"),
                        cx,
                    );
                }
            }
            Some(LspServerStatus::Unavailable) | None => {
                if let Some(spec) = meow_lsp::registry::spec_for_language(&lang_id) {
                    self.push_toast(
                        ToastKind::Warning,
                        format!("LSP off for {lang_id} — install `{}` on PATH", spec.binary),
                        cx,
                    );
                } else {
                    self.push_toast(
                        ToastKind::Info,
                        format!("No LSP configured for {lang_id}"),
                        cx,
                    );
                }
            }
        }
    }
    /// Jump to `path`:`line`:`col`, attach a `Diag` + `Sel` context pill,
    /// open the Luna dock in Controlled mode, pre-fill the composer, and send
    /// the message to Luna.
    pub(crate) fn apply_fix_with_luna(
        &mut self,
        path: &Path,
        line: usize,
        col: usize,
        message: &str,
        cx: &mut Context<Self>,
    ) {
        // Jump to the diagnostic first so the cursor is on the offending line
        // (the `Sel` pill resolves from the cursor position).
        self.open_file_at(path.to_path_buf(), line, col, cx);
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.set_cursor_position(Position { line, col });
        }
        self.sync_scroll(line);

        let path_str = path.to_string_lossy().to_string();

        // Diag pill: injects this file's diagnostics.
        let diag_pill = ContextPill {
            path: path_str.clone(),
            line_range: Some((line + 1, line + 1)),
            kind: meow_core::luna::ContextPillKind::Diag,
            pinned: false,
        };
        // Sel pill: injects ±15 lines around the diagnostic.
        let sel_pill = ContextPill {
            path: path_str,
            line_range: Some((
                line.saturating_sub(DIAG_SEL_RADIUS) + 1,
                line + DIAG_SEL_RADIUS + 1,
            )),
            kind: meow_core::luna::ContextPillKind::Sel,
            pinned: false,
        };
        self.luna_ui.context = vec![diag_pill, sel_pill];

        self.luna_ui.chat_input = format!("Fix this diagnostic: {message}");

        // Switch Luna to Controlled mode and open the Chat tab.
        self.luna.luna_mode = LunaMode::Controlled;
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = crate::luna::dock_tabs::LunaTab::Chat;
        self.focus_luna_pane();

        crate::luna::composer_input::send_luna_message(self, cx);
    }
}
