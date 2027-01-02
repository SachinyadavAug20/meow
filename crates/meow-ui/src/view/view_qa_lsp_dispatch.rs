//! Dispatch for LSP/dialog QA actions.
//!
//! Extracted from [`crate::view::view_qa_lsp`] to keep that module under the
//! LOC cap. Routes a `MEOW_QA_ACTION` string to the corresponding state
//! seeder on [`crate::view::EditorView`].

use crate::view::EditorView;
use gpui::Context;

/// Apply an LSP/dialog QA action. Returns `true` when `action` was handled
/// (so `view_qa.rs` can skip its own handling).
pub(crate) fn apply_qa_lsp_action(
    view: &mut EditorView,
    action: &str,
    cx: &mut Context<EditorView>,
) -> bool {
    match action {
        "lsp_diagnostics" => view.qa_lsp_diagnostics(cx),
        "lsp_completion" => view.qa_lsp_completion(cx),
        "lsp_hover" => view.qa_lsp_hover(cx),
        "lsp_rename" => view.qa_lsp_rename(cx),
        "unsaved_dialog" => view.qa_unsaved_dialog(cx),
        "save_as_dialog" => view.qa_save_as_dialog(cx),
        "light_command_palette" => view.qa_light_command_palette(cx),
        _ => false,
    }
}
