//! Zero-external-server LSP & dialog QA fixtures.
//!
//! Seeds synthetic LSP/intelliSense/dialog state directly into the engine's
//! pure state (no `rust-analyzer`, no `tokio`, no network) so
//! `MEOW_QA_ACTION` can deterministically reach each LSP/dialog screenshot
//! state in well under 1.2s. The renderers in [`crate::view::view_render_overlays`]
//! paint this state on every frame, so capturing a screenshot is enough to
//! pixel-inspect it.

use crate::view::EditorView;
use gpui::Context;
use meow_engine::completion_state::EngineCompletionItem;
use meow_engine::lsp_state::{
    CompletionKind as EngineCompletionKind, DiagnosticSeverity, EngineDiagnostic,
};
use meow_engine::session_dialog::{ConfirmDialog, PendingAction, btn};
use std::path::PathBuf;

impl EditorView {
    /// Apply an LSP/dialog QA action. Returns `true` when `action` was handled
    /// (so `view_qa.rs` can skip its own handling).
    pub(crate) fn apply_qa_lsp_action(&mut self, action: &str, cx: &mut Context<Self>) -> bool {
        match action {
            "lsp_diagnostics" => self.qa_lsp_diagnostics(cx),
            "lsp_completion" => self.qa_lsp_completion(cx),
            "lsp_hover" => self.qa_lsp_hover(cx),
            "lsp_rename" => self.qa_lsp_rename(cx),
            "unsaved_dialog" => self.qa_unsaved_dialog(cx),
            "save_as_dialog" => self.qa_save_as_dialog(cx),
            "light_command_palette" => self.qa_light_command_palette(cx),
            _ => false,
        }
    }

    /// Seed 2 synthetic diagnostics (1 Error, 1 Warning); token spans located
    /// dynamically so underlines land on `activity_rail` and `PreviewState`.
    fn qa_lsp_diagnostics(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.session
            .lsp_state
            .set_active_server("rust".to_string(), "rust-analyzer".to_string());
        let mut diags = Vec::new();
        let mut add = |token: &str, severity: DiagnosticSeverity, message: &str| {
            let Some(buf) = self.session.workspace.active_buffer() else {
                return;
            };
            for line in 0..buf.line_count() {
                let text = buf.line_str(line).unwrap_or_default();
                if let Some(col) = text.find(token) {
                    diags.push(EngineDiagnostic {
                        line,
                        start_col: col,
                        end_col: col + token.len(),
                        severity,
                        message: message.to_string(),
                        source: None,
                    });
                    return;
                }
            }
        };
        let m1 = "cannot find value `activity_rail` in this scope";
        let m2 = "unused import: `PreviewState`";
        add("activity_rail", DiagnosticSeverity::Error, m1);
        add("PreviewState", DiagnosticSeverity::Warning, m2);
        self.session.lsp_state.set_diagnostics(path, diags);
        cx.notify();
        true
    }

    /// Open the IntelliSense popup with 8 realistic items covering a spread of
    /// kinds (`fn`, `st`, `en`, `vr`, `kw`, `mod`, …), an active row highlight,
    /// right-aligned detail, and a 1-line doc footer for the selected item.
    fn qa_lsp_completion(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        let items = vec![
            EngineCompletionItem {
                label: "fn main".to_string(),
                detail: Some("function".to_string()),
                documentation: Some("Entry point of the program.".to_string()),
                insert_text: None,
                kind: EngineCompletionKind::Function,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "struct App".to_string(),
                detail: Some("struct".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Struct,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "enum Mode".to_string(),
                detail: Some("enum".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Enum,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "variable_count".to_string(),
                detail: Some("i32".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Variable,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "while".to_string(),
                detail: Some("keyword".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Keyword,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "mod io".to_string(),
                detail: Some("module".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Module,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "field_name".to_string(),
                detail: Some("String".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Field,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "text_label".to_string(),
                detail: Some("&str".to_string()),
                documentation: None,
                insert_text: None,
                kind: EngineCompletionKind::Text,
                is_snippet: false,
            },
        ];
        let buf = self
            .session
            .workspace
            .active_buffer()
            .expect("buffer open for completion QA");
        let pos = buf.cursor_position();
        self.session.completion_state.completion.open(
            pos.line,
            pos.col,
            "".to_string(),
            items,
            false,
        );
        cx.notify();
        true
    }

    /// Open the floating `K` Hover Card with one diagnostic line and a
    /// Markdown signature/doc snippet anchored near the cursor.
    fn qa_lsp_hover(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.session.lsp_state.show_hover(
            "pub fn apply_qa_lsp_action(action: &str, cx: &mut Context<Self>) -> bool\n\nApplies a one-off LSP/dialog QA action requested via `MEOW_QA_ACTION`.".to_string(),
            vec![
                "error: cannot find value `activity_rail` in this scope".to_string(),
                "warning: unused import: `PreviewState`".to_string(),
            ],
            0,
            0,
        );
        cx.notify();
        true
    }

    /// Show both the slim floating Signature Help bar (above) and the sharp
    /// `grn` Rename prompt (below) pre-filled with the identifier under the
    /// cursor, placed on a mid-screen line so both sit cleanly on screen.
    fn qa_lsp_rename(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        // Place the cursor on a mid-screen line (Line 12) so the Signature
        // Help bar (above) and Rename prompt (below) both fit on screen.
        let rename_line = 12usize;
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(meow_core::Position {
                line: rename_line,
                col: 0,
            });
        }
        let buf = self
            .session
            .workspace
            .active_buffer()
            .expect("buffer open for rename QA");
        let pos = buf.cursor_position();
        let line_text = buf.line_str(pos.line).unwrap_or_default();
        let ident = meow_engine::completion_state::word_at(&line_text, pos.col)
            .unwrap_or_else(|| "action".to_string());

        self.session.completion_state.signature.show(
            format!("fn {ident}(action: &str, cx: &mut Context<Self>) -> bool"),
            Some(1),
            Some("Applies a one-off QA action requested via `MEOW_QA_ACTION`.".to_string()),
        );
        self.session
            .completion_state
            .rename
            .open(ident, pos.line, pos.col);
        cx.notify();
        true
    }

    /// Mark the active buffer dirty and open the centered `ConfirmDialog::UnsavedSingle`
    /// (`Save` / `Don't Save` / `Cancel`).
    fn qa_unsaved_dialog(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("README.md");
        self.open_file(path.clone(), cx);
        let id = self
            .session
            .workspace
            .active_buffer()
            .map(|b| b.id)
            .expect("active buffer for unsaved dialog");
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.dirty = true;
        }
        let filename = self
            .session
            .workspace
            .active_buffer()
            .map(|b| b.title().to_string())
            .unwrap_or_else(|| "README.md".to_string());
        self.session.dialog_state.dialog = Some(ConfirmDialog::UnsavedSingle {
            buffer_id: id,
            filename,
            rel_path: Some("README.md".to_string()),
            pending: PendingAction::CloseTab(id),
            focused_btn: btn::SAVE,
        });
        cx.notify();
        true
    }

    /// Open the centered `ConfirmDialog::SaveAs` input dialog pre-filled with a
    /// relative path.
    fn qa_save_as_dialog(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("README.md");
        self.open_file(path.clone(), cx);
        let id = self
            .session
            .workspace
            .active_buffer()
            .map(|b| b.id)
            .expect("active buffer for save-as dialog");
        self.session.dialog_state.dialog = Some(ConfirmDialog::SaveAs {
            buffer_id: id,
            input: "docs/screenshots/copy.md".to_string(),
            cursor: 0,
            error: None,
            after_save: None,
        });
        cx.notify();
        true
    }

    /// Switch to `GitHub Light` and open the bottom-anchored Command Palette
    /// sheet to verify light-theme scrim, accent stripe, row highlight, and
    /// bordered keycap contrast.
    fn qa_light_command_palette(&mut self, cx: &mut Context<Self>) -> bool {
        self.session.workspace.home_screen = false;
        self.theme_engine.switch("github-light");
        self.theme = self.theme_engine.current_theme().clone();
        self.palette_open(cx);
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_items_have_expected_kind_labels() {
        let kinds = [
            EngineCompletionKind::Function,
            EngineCompletionKind::Struct,
            EngineCompletionKind::Enum,
            EngineCompletionKind::Variable,
            EngineCompletionKind::Keyword,
            EngineCompletionKind::Module,
        ];
        let labels: Vec<&str> = kinds.iter().map(|k| k.badge_label()).collect();
        assert_eq!(labels, ["fn", "st", "en", "vr", "kw", "md"]);
    }
}
