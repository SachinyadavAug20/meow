//! "Fix with Luna" action for a Problems diagnostic.
//!
//! Jumps to the diagnostic, attaches a `Diag` + `Sel` (±15 lines) context
//! pill, opens the Luna dock in Controlled mode, pre-fills the composer, and
//! sends the message to Luna.

use crate::view::EditorView;
use gpui::Context;
use meow_core::Position;
use meow_core::luna::ContextPill;
use meow_engine::luna::LunaMode;
use std::path::Path;

/// Number of buffer lines to capture around a diagnostic for the `Sel` pill.
const DIAG_SEL_RADIUS: usize = 15;

impl EditorView {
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

        // Switch Luna to Controlled mode and open the dock.
        self.luna.luna_mode = LunaMode::Controlled;
        self.luna_ui.luna_open = true;

        crate::luna::composer_input::send_luna_message(self, cx);
    }
}
