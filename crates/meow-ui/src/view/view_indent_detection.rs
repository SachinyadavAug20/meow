//! Indentation style auto-detection for the active buffer.
//!
//! Called each render frame to keep `EditorView.indent_style` current.

use crate::view::EditorView;
use meow_core::indent_detection::detect_indent;
use meow_core::large_file::LargeFileMode;

/// Auto-detect the indentation style of the active buffer so the status bar
/// indentation cell stays current (Spaces: 4 / Tabs: 4, etc.).
///
/// Skipped for large files to avoid a per-frame full-buffer scan that would
/// hurt 120 FPS.
pub(crate) fn auto_detect_indent_style(view: &mut EditorView) {
    if let Some(buf) = view.session.workspace.active_buffer() {
        if buf.large_file_mode != LargeFileMode::Normal {
            return;
        }
        let text: String = (0..buf.line_count().min(200))
            .filter_map(|l| buf.line_str(l))
            .collect::<Vec<_>>()
            .join("\n");
        view.indent_style = detect_indent(&text);
    }
}

/// Detect the dominant line ending (`LF` / `CRLF`) of the active buffer,
/// defaulting to `LF` when no buffer is open.
///
/// Skipped for large files to avoid a per-frame scan.
pub(crate) fn compute_line_ending(view: &EditorView) -> &'static str {
    let Some(buf) = view.get_buffer() else {
        return "LF";
    };
    if buf.large_file_mode != LargeFileMode::Normal {
        return "LF";
    }
    let sample: String = (0..buf.line_count().min(50))
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    crate::status_bar_encoding::detect_line_ending(&sample)
}
