//! Go-to-line input parsing.
//!
//! Parses `line` or `line:col` (1-indexed) input for the Go-to-Line modal and
//! produces a live one-line preview of the target line.

use crate::view::EditorView;

/// Parse the go-to-line input into `(line, col, preview_text, valid)`.
///
/// `preview_text` shows `L{line}: {line text}`. `valid` is false when the line
/// is out of range (it will be clamped on jump).
pub(crate) fn parse_goto_input(input: &str, view: &EditorView) -> (usize, usize, String, bool) {
    let buf = view.session.workspace.active_buffer();
    let line_count = buf.map(|b| b.line_count()).unwrap_or(1);

    let (line, col) = if let Some((l, c)) = input.split_once(':') {
        (
            l.parse::<usize>().unwrap_or(0),
            c.parse::<usize>().unwrap_or(0),
        )
    } else {
        (input.parse::<usize>().unwrap_or(0), 0)
    };

    let clamped_line = line.clamp(1, line_count);
    let preview = buf
        .and_then(|b| b.line_str(clamped_line.saturating_sub(1)))
        .map(|t| {
            if t.trim().is_empty() {
                format!("L{}: (empty line)", clamped_line)
            } else {
                format!("L{}: {}", clamped_line, t.trim())
            }
        })
        .unwrap_or_else(|| format!("L{}", clamped_line));

    let line_len = buf
        .and_then(|b| b.line_len(clamped_line.saturating_sub(1)))
        .unwrap_or(0);
    let valid = line >= 1 && line <= line_count && (col == 0 || col <= line_len);
    (clamped_line, col, preview, valid)
}
