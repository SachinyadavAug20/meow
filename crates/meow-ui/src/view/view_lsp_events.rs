//! Handling of `LspEvent`s from the wake task and dispatch of pending LSP
//! actions (`gd`, `K`, `]d`, `[d`, completion, format) set by the engine.

use gpui::Context;
use meow_engine::lsp_state::LspServerStatus;
use meow_lsp::types::*;

use crate::toast::ToastKind;
use crate::view::EditorView;

impl EditorView {
    /// Handle one `LspEvent` from the manager wake task.
    pub(crate) fn handle_lsp_event(&mut self, event: LspEvent, cx: &mut Context<Self>) {
        match event {
            LspEvent::ServerStarting { language, .. } => {
                self.session.lsp_state.set_server_starting(language);
            }
            LspEvent::ServerReady {
                language,
                server_name,
            } => {
                self.session
                    .lsp_state
                    .set_active_server(language, server_name);
            }
            LspEvent::ServerUnavailable { language, .. } => {
                self.session
                    .lsp_state
                    .set_server_status(language, LspServerStatus::Unavailable);
            }
            LspEvent::ServerExited { language, .. } => {
                self.session
                    .lsp_state
                    .set_server_status(language.clone(), LspServerStatus::Crashed);
                self.push_toast(
                    ToastKind::Warning,
                    format!("LSP server ({language}) exited — click LSP status to restart"),
                    cx,
                );
            }
            LspEvent::Diagnostics { path, items } => {
                let engine_items: Vec<meow_engine::lsp_state::EngineDiagnostic> = items
                    .into_iter()
                    .map(|d| meow_engine::lsp_state::EngineDiagnostic {
                        line: d.range.start.line as usize,
                        start_col: d.range.start.col as usize,
                        end_col: d.range.end.col as usize,
                        severity: crate::view::view_lsp::to_severity(d.severity),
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
            LspEvent::Completion {
                request_id: _,
                path,
                items,
                is_incomplete: _,
            } => {
                // Ignore completion responses for buffers that are no longer
                // active (e.g. the user closed the tab while the request was
                // in flight).
                let active_path = self.get_buffer().and_then(|b| b.path.clone());
                if active_path.as_ref() != Some(&path) {
                    return;
                }
                self.populate_completion_from_lsp(items);
            }
            LspEvent::SignatureHelp {
                request_id: _,
                label,
                active_param,
                docs,
            } => {
                self.session
                    .completion_state
                    .signature
                    .show(label, active_param, docs);
            }
            LspEvent::Formatting {
                request_id: _,
                path: _,
                edits,
            } => {
                if let Some(buf) = self.session.workspace.active_buffer_mut() {
                    let text_edits: Vec<meow_engine::completion_state::TextEdit> = edits
                        .into_iter()
                        .map(|e| {
                            let start = crate::view::view_lsp_complete::utf16_to_char_col(
                                &buf.line_str(e.range.start.line as usize)
                                    .unwrap_or_default(),
                                e.range.start.col,
                            );
                            let end = crate::view::view_lsp_complete::utf16_to_char_col(
                                &buf.line_str(e.range.end.line as usize).unwrap_or_default(),
                                e.range.end.col,
                            );
                            meow_engine::completion_state::TextEdit {
                                start_line: e.range.start.line as usize,
                                start_char: start,
                                end_line: e.range.end.line as usize,
                                end_char: end,
                                new_text: e.new_text,
                            }
                        })
                        .collect();
                    meow_engine::completion_state::apply_text_edits(buf, text_edits);
                    cx.notify();
                }
            }
            LspEvent::WorkspaceEdit { changes } => {
                self.apply_workspace_edit(changes);
                cx.notify();
            }
            LspEvent::InlayHint {
                request_id: _,
                path,
                hints,
            } => {
                if self.nav_ui.settings_inlay_hints {
                    if let Some(buf) = self.session.workspace.active_buffer()
                        && buf.path.as_deref() == Some(path.as_path())
                        && buf.large_file_mode == meow_core::large_file::LargeFileMode::Normal
                    {
                        self.nav_ui.inlay_hints.insert(path, hints);
                    } else {
                        self.nav_ui.inlay_hints.remove(&path);
                    }
                } else {
                    self.nav_ui.inlay_hints.remove(&path);
                }
                cx.notify();
            }
        }
    }

    /// Dispatch a pending LSP action set by the engine (`gd`, `K`, `]d`,
    /// `[d`, completion, format). Call after `session.handle_key`.
    pub(crate) fn lsp_dispatch_pending(&mut self, cx: &mut Context<Self>) {
        let Some(action) = self.session.lsp_state.pending_lsp_action else {
            return;
        };
        self.session.lsp_state.pending_lsp_action = None;
        match action {
            meow_engine::lsp_state::LspPendingAction::GoToDefinition => {
                if let Some(buf) = self.get_buffer() {
                    let Some(path) = buf.path.clone() else {
                        return;
                    };
                    let language_id = crate::view::view_lsp::language_id_string(buf.language);
                    if language_id.is_empty() {
                        return;
                    }
                    let pos = buf.cursor_position();
                    let line_text = buf.line_str(pos.line).unwrap_or_default();
                    let _ = self.lsp.request_definition(
                        &path,
                        &language_id,
                        pos.line as u32,
                        pos.col as u32,
                        &line_text,
                    );
                }
            }
            meow_engine::lsp_state::LspPendingAction::RequestHover => {
                if let Some(buf) = self.get_buffer() {
                    let Some(path) = buf.path.clone() else {
                        return;
                    };
                    let language_id = crate::view::view_lsp::language_id_string(buf.language);
                    if language_id.is_empty() {
                        return;
                    }
                    let pos = buf.cursor_position();
                    let line_text = buf.line_str(pos.line).unwrap_or_default();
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
                    let _ = self.lsp.request_hover(
                        &path,
                        &language_id,
                        pos.line as u32,
                        pos.col as u32,
                        &line_text,
                    );
                }
            }
            meow_engine::lsp_state::LspPendingAction::NextDiagnostic => {
                self.lsp_jump_to_diagnostic(true, cx);
            }
            meow_engine::lsp_state::LspPendingAction::PrevDiagnostic => {
                self.lsp_jump_to_diagnostic(false, cx);
            }
            meow_engine::lsp_state::LspPendingAction::CompleteRequest => {
                self.request_completion_at_cursor(cx);
            }
            meow_engine::lsp_state::LspPendingAction::CompleteAccept => {
                if let Some(buf) = self.session.workspace.active_buffer() {
                    let cur_col = buf.cursor_position().col;
                    self.accept_completion(cx, cur_col);
                }
            }
            meow_engine::lsp_state::LspPendingAction::FormatDocument => {
                self.request_format(cx);
            }
            meow_engine::lsp_state::LspPendingAction::SymbolRename => {
                if let Some(buf) = self.get_buffer() {
                    let pos = buf.cursor_position();
                    let line_text = buf.line_str(pos.line).unwrap_or_default();
                    if let Some(ident) = meow_engine::rename_dialog::word_at(&line_text, pos.col) {
                        self.session
                            .completion_state
                            .rename
                            .open(ident, pos.line, pos.col);
                        cx.notify();
                    }
                }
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
