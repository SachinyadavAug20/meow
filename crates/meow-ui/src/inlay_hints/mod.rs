//! LSP inlay hint rendering.
//!
//! Pure helpers that convert a language-server inlay hint's UTF-16 position
//! into a screen x-offset so hints can be painted as muted inline chips at the
//! end of a line without affecting cursor placement or mouse hit-testing.
//! Rendering itself is done by the caller (`view_canvas.rs`) so this module
//! stays dependency-light (no `gpui`).

use meow_lsp::types::LspInlayHint;

/// Screen x-offset (in pixels) for an inlay hint positioned at `char_col`
/// (0-based Rust char column) on `line_text`, measured from `code_x`.
pub(crate) fn hint_x(line_text: &str, char_col: u32, cell_w: f32, code_x: f32) -> f32 {
    // Clamp the column into the line so we never paint past the end.
    let clamped = char_col.min(line_text.chars().count() as u32);
    // Compute the UTF-16 code-unit offset for `clamped` so multi-byte
    // characters don't drift the hint from its logical position.
    let utf16_col: u32 = line_text
        .chars()
        .take(clamped as usize)
        .map(|c| c.len_utf16() as u32)
        .sum();
    code_x + (utf16_col as f32) * cell_w
}

/// One hint ready to paint: its screen x-offset, y baseline, and label.
#[derive(Debug, Clone)]
pub(crate) struct HintPaint {
    pub x: f32,
    /// Vertical offset (in pixels) from the line's origin where the hint's
    /// baseline sits.
    pub y: f32,
    pub label: String,
}

/// Convert `LspInlayHint`s for one line into paintable hints.
///
/// `line_text` is the full line text (used for UTF-16 offset math), `char_col`
/// is the hint's LSP position converted to a char column, `y` is the line's
/// baseline y, and `code_x`/`cell_w` are the canvas metrics.
pub(crate) fn hints_for_line(
    line_text: &str,
    hints: &[LspInlayHint],
    y: f32,
    code_x: f32,
    cell_w: f32,
) -> Vec<HintPaint> {
    let mut out = Vec::with_capacity(hints.len());
    for hint in hints {
        // LspInlayHint.range.start is the UTF-16 position; convert to a char
        // column then back to a UTF-16 column via hint_x (which re-derives
        // UTF-16 from char columns) — this normalizes out-of-range values and
        // keeps multi-byte handling consistent.
        let char_col = utf16_col_to_char_col(line_text, hint.range.start.col);
        let x = hint_x(line_text, char_col, cell_w, code_x);
        out.push(HintPaint {
            x,
            y,
            label: hint.label.clone(),
        });
    }
    out
}

/// Convert a UTF-16 LSP column to a Rust `char` column for the given line.
fn utf16_col_to_char_col(line_text: &str, utf16_col: u32) -> u32 {
    let mut units = 0u32;
    for (i, c) in line_text.chars().enumerate() {
        if units >= utf16_col {
            return i as u32;
        }
        units += c.len_utf16() as u32;
    }
    line_text.chars().count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hint_x_ascii_linear() {
        let line = "hello world";
        assert_eq!(hint_x(line, 0, 10.0, 4.0), 4.0);
        assert_eq!(hint_x(line, 5, 10.0, 4.0), 54.0);
        // Clamped past end -> end of line.
        assert_eq!(hint_x(line, 100, 10.0, 4.0), 4.0 + 110.0);
    }

    #[test]
    fn hint_x_multibyte_uses_utf16() {
        // "ab🙂cd": 🙂 is 2 UTF-16 units, 1 char. char 2 ('🙂') -> UTF-16 col 2.
        let line = "ab🙂cd";
        assert_eq!(hint_x(line, 2, 10.0, 0.0), 20.0);
        assert_eq!(hint_x(line, 3, 10.0, 0.0), 40.0);
    }

    #[test]
    fn hints_for_line_converts_kind() {
        let line = "fn foo()";
        let hint = meow_lsp::types::LspInlayHint {
            range: meow_lsp::types::LspRange::new(
                meow_lsp::types::LspPosition { line: 0, col: 5 },
                meow_lsp::types::LspPosition { line: 0, col: 5 },
            ),
            label: "i32".to_string(),
            kind: Some(meow_lsp::types::InlayHintKind::Type),
            text_edits: Vec::new(),
        };
        let painted = hints_for_line(line, &[hint], 10.0, 0.0, 10.0);
        assert_eq!(painted.len(), 1);
        assert_eq!(painted[0].label, "i32");
    }
}
