//! Indentation style auto-detection for the active buffer.
//!
//! Called each render frame to keep `EditorView.indent_style` current.

use crate::view::EditorView;
use meow_core::indent_detection::detect_indent;

/// Auto-detect the indentation style of the active buffer so the status bar
/// indentation cell stays current (Spaces: 4 / Tabs: 4, etc.).
pub(crate) fn auto_detect_indent_style(view: &mut EditorView) {
    if let Some(buf) = view.session.workspace.active_buffer() {
        let text: String = (0..buf.line_count().min(200))
            .filter_map(|l| buf.line_str(l))
            .collect::<Vec<_>>()
            .join("\n");
        view.indent_style = detect_indent(&text);
    }
}

/// Detect the dominant line ending (`LF` / `CRLF`) of the active buffer,
/// defaulting to `LF` when no buffer is open.
pub(crate) fn compute_line_ending(view: &EditorView) -> &'static str {
    view.get_buffer()
        .map(|buf| {
            let sample: String = (0..buf.line_count().min(50))
                .filter_map(|l| buf.line_str(l))
                .collect::<Vec<_>>()
                .join("\n");
            crate::status_bar_encoding::detect_line_ending(&sample)
        })
        .unwrap_or("LF")
}
