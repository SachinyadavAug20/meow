//! Handling of `LspEvent`s from the wake task and dispatch of pending LSP
//! actions (`gd`, `K`, `]d`, `[d`) set by the engine.

use gpui::Context;
use meow_lsp::types::*;

use crate::view::EditorView;

impl EditorView {
    /// Handle one `LspEvent` from the manager wake task.
    pub(crate) fn handle_lsp_event(&mut self, event: LspEvent, cx: &mut Context<Self>) {
        match event {
            LspEvent::ServerReady {
                language,
                server_name,
            } => {
                self.session
                    .lsp_state
                    .set_active_server(language, server_name);
            }
            LspEvent::ServerUnavailable { language, .. } => {
                self.session.lsp_state.clear_active_server(&language);
            }
            LspEvent::ServerExited { language, .. } => {
                self.session.lsp_state.clear_active_server(&language);
            }
            LspEvent::Diagnostics { path, items } => {
                let engine_items: Vec<meow_engine::lsp_state::EngineDiagnostic> = items
                    .into_iter()
                    .map(|d| meow_engine::lsp_state::EngineDiagnostic {
                        line: d.range.start.line as usize,
                        start_col: d.range.start.col as usize,
                        end_col: d.range.end.col as usize,
                        severity: crate::view_lsp::to_severity(d.severity),
                        message: d.message,
                        source: d.source,
                    })
                    .collect();
                self.session.lsp_state.set_diagnostics(path, engine_items);
            }
            LspEvent::Hover {
                request_id: _,
                path: _,
                hover,
            } => {
                if let Some(hover) = hover {
                    self.session
                        .lsp_state
                        .show_hover(hover.contents_markdown, Vec::new(), 0, 0);
                }
            }
            LspEvent::Definition {
                request_id: _,
                locations,
            } => {
                if let Some(loc) = locations.into_iter().next() {
                    self.lsp_goto_location(loc, cx);
                }
            }
            LspEvent::Completion { .. }
            | LspEvent::SignatureHelp { .. }
            | LspEvent::Formatting { .. } => {}
        }
    }

    /// Dispatch a pending LSP action set by the engine (`gd`, `K`, `]d`,
    /// `[d`). Call after `session.handle_key`.
    pub(crate) fn lsp_dispatch_pending(&mut self, cx: &mut Context<Self>) {
        let Some(action) = self.session.lsp_state.pending_lsp_action else {
            return;
        };
        self.session.lsp_state.pending_lsp_action = None;
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let language_id = crate::view_lsp::language_id_string(buf.language);
        if language_id.is_empty() {
            return;
        }
        let pos = buf.cursor_position();
        let line_text = buf.line_str(pos.line).unwrap_or_default();
        match action {
            meow_engine::lsp_state::LspPendingAction::GoToDefinition => {
                self.lsp.request_definition(
                    &path,
                    &language_id,
                    pos.line as u32,
                    pos.col as u32,
                    &line_text,
                );
            }
            meow_engine::lsp_state::LspPendingAction::RequestHover => {
                let line_diags: Vec<String> = self
                    .session
                    .lsp_state
                    .diagnostics_at_line(&path, pos.line)
                    .iter()
                    .map(|d| d.message.clone())
                    .collect();
                let markdown = if line_diags.is_empty() {
                    String::new()
                } else {
                    line_diags.join("\n")
                };
                self.session
                    .lsp_state
                    .show_hover(markdown, line_diags, pos.line, pos.col);
                self.lsp.request_hover(
                    &path,
                    &language_id,
                    pos.line as u32,
                    pos.col as u32,
                    &line_text,
                );
            }
            meow_engine::lsp_state::LspPendingAction::NextDiagnostic => {
                self.lsp_jump_to_diagnostic(true, cx);
            }
            meow_engine::lsp_state::LspPendingAction::PrevDiagnostic => {
                self.lsp_jump_to_diagnostic(false, cx);
            }
        }
    }

    /// Jump to the next/previous diagnostic on the active buffer's path.
    fn lsp_jump_to_diagnostic(&mut self, next: bool, cx: &mut Context<Self>) {
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let Some(path) = buf.path.clone() else {
            return;
        };
        let pos = buf.cursor_position();
        let target = if next {
            self.session
                .lsp_state
                .next_diagnostic(&path, pos.line, pos.col)
        } else {
            self.session
                .lsp_state
                .prev_diagnostic(&path, pos.line, pos.col)
        };
        let Some((line, col)) = target else {
            return;
        };
        buf.set_cursor_position(meow_core::Position { line, col });
        self.sync_scroll(line);
        self.session
            .workspace
            .set_status(format!("Diagnostic at line {}", line + 1));
        cx.notify();
    }

    /// Open/switch to `loc.path` and move the cursor to `loc.range.start`.
    fn lsp_goto_location(&mut self, loc: LspLocation, cx: &mut Context<Self>) {
        self.open_file_at(
            loc.path,
            loc.range.start.line as usize,
            loc.range.start.col as usize,
            cx,
        );
    }
}
