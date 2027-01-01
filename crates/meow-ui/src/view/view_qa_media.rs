//! v0.2.0 feature QA actions for headless media capture.
//!
//! Seeds deterministic UI state so `MEOW_QA_ACTION` can reach each new
//! v0.2.0 feature screenshot state without network, LLM, or user input.
//! Follows the same pattern as `view_qa_lsp.rs` and `view_qa_luna.rs`.
//!
//! Wave 17-20 actions (`multi_tab_runner_hud`, `inlay_hints_rulers`,
//! `recent_projects_todos`, `scratchpad_json`, `system_health`) live in the
//! sibling `view_qa_media_ext.rs` so this file stays under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_core::Position;
use meow_core::multi_cursor::{CursorRange, MultiCursor};
use meow_engine::git_blame::BlameInfo;

impl EditorView {
    /// Sticky Scroll: open a Rust file with nested scopes and enable sticky
    /// scroll so a parent scope header pins at the top of the canvas.
    fn qa_sticky_scroll(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.settings_sticky_scroll = true;
        cx.notify();
        true
    }

    /// Split Editor + tab context menu area: open two files side by side via
    /// the split toggle so the draggable split panes and tab bar are visible.
    fn qa_split_context_menu(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.open_file(
            std::path::PathBuf::from("crates/meow-core/src/buffer.rs"),
            cx,
        );
        let current_idx = self.session.workspace.active_buffer;
        let buffer_count = self.session.workspace.buffers.len();
        self.split.toggle(current_idx, buffer_count);
        if self.split.enabled {
            self.focus_secondary_pane();
        }
        cx.notify();
        true
    }

    /// Multi-cursor: seed three cursor carets so the `[N cursors]` badge and
    /// multiple carets render in the editor.
    fn qa_multi_cursor(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        if let Some(buf) = self.session.workspace.active_buffer() {
            let pos = buf.cursor_position();
            let mut ranges = vec![
                CursorRange::caret(Position {
                    line: pos.line,
                    col: pos.col,
                }),
                CursorRange::caret(Position {
                    line: pos.line.saturating_add(2),
                    col: pos.col,
                }),
                CursorRange::caret(Position {
                    line: pos.line.saturating_add(4),
                    col: pos.col,
                }),
            ];
            if ranges.len() > buf.line_count() {
                ranges = vec![CursorRange::caret(pos)];
            }
            self.session.multi_cursor = Some(MultiCursor { ranges, primary: 0 });
        }
        cx.notify();
        true
    }

    /// Word-level split diff: open a `CompareDiff` overlay so the
    /// `Unified | Split` side-by-side word-level diff viewer is visible.
    fn qa_split_diff(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.compare_diff = Some(crate::view::CompareDiff {
            title: "crates/meow-ui/src/view.rs | crates/meow-core/src/buffer.rs".to_string(),
            diff: "--- a/crates/meow-ui/src/view.rs\n+++ b/crates/meow-core/src/buffer.rs\n@@ -10,7 +10,7 @@\n fn render(\n     &mut self,\n-    window: &mut Window,\n+    window: &mut Window,\n     cx: &mut Context<Self>,\n )\n {\n     div()\n }\n".to_string(),
        });
        cx.notify();
        true
    }

    /// Inline Git Blame: seed blame info and enable the inline blame toggle so
    /// the muted blame annotation renders at the end of the cursor line.
    fn qa_git_blame(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.session.workspace.git_blame_inline = true;
        self.git_blame_info = Some(BlameInfo {
            commit: "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0".to_string(),
            author: "Sachin".to_string(),
            date: "2026-12-15 14:32:00 +0000".to_string(),
            summary: "Add sticky scroll and split diff views".to_string(),
        });
        cx.notify();
        true
    }

    /// Settings AI & BYOK Control Center: open the Preferences modal and land
    /// on the BYOK (last) section by selecting a high index that clamps to the
    /// final row.
    fn qa_settings_byok(&mut self, cx: &mut Context<Self>) -> bool {
        crate::view_settings::state::open_settings(self, cx);
        // Clamp to the last settings row, which lives in the BYOK section
        // (sections render in order: Appearance, Editing, Lsp, Byok).
        self.settings_selected = usize::MAX;
        cx.notify();
        true
    }

    /// Inline Ctrl+K AI Edit bar with slash prompt picker open.
    fn qa_ctrl_k_slash(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.luna_ui.inline_edit_open = true;
        self.luna_ui.inline_edit_input = "/review".to_string();
        self.focus_stack
            .push(crate::focus_stack::UiLayer::InlineEdit);
        cx.notify();
        true
    }

    /// Document Outline sidebar: open the outline panel (replaces explorer in
    /// the sidebar slot) so kind badges and the outline tree render.
    fn qa_outline(&mut self, cx: &mut Context<Self>) -> bool {
        self.toggle_outline(cx);
        true
    }

    /// Zen Mode: hide all chrome (sidebars, Luna dock, drawer, minimap) and
    /// center the editor canvas.
    fn qa_zen_mode(&mut self, cx: &mut Context<Self>) -> bool {
        self.zen_enter();
        cx.notify();
        true
    }
}

/// Apply a v0.2.0 feature QA action. Returns `true` when `action` was handled.
pub(crate) fn apply_qa_media_action(
    action: &str,
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
) -> bool {
    let r = match action {
        "sticky_scroll" => view.qa_sticky_scroll(cx),
        "split_context_menu" => view.qa_split_context_menu(cx),
        "multi_cursor" => view.qa_multi_cursor(cx),
        "split_diff" => view.qa_split_diff(cx),
        "git_blame" => view.qa_git_blame(cx),
        "settings_byok" => view.qa_settings_byok(cx),
        "ctrl_k_slash" => view.qa_ctrl_k_slash(cx),
        "outline" => view.qa_outline(cx),
        "zen_mode" => view.qa_zen_mode(cx),
        // Wave 17-20 actions implemented in `view_qa_media_ext.rs`.
        "multi_tab_runner_hud" => view.qa_multi_tab_runner_hud(cx),
        "inlay_hints_rulers" => view.qa_inlay_hints_rulers(cx),
        "recent_projects_todos" => view.qa_recent_projects_todos(cx),
        "scratchpad_json" => view.qa_scratchpad_json(cx),
        "system_health" => view.qa_system_health(cx),
        _ => return false,
    };
    view.reconcile_focus_stack();
    cx.notify();
    r
}
