//! Canvas-pane helper logic extracted from `view_canvas.rs` to keep that file
//! under the LOC cap.
//!
//! These are pure computations over `EditorView` state (word-occurrence
//! highlighting, folded-line hiding, and shaped-line building) with no
//! painting, so they belong in the canvas layer rather than the view layer.

use std::collections::HashSet;

use crate::canvas::canvas_cache::ShapedLineCache;
use crate::canvas::canvas_row::CanvasRow;
use crate::canvas::canvas_text;
use crate::view::{BufferSnapshot, EditorView};
use gpui::{Font, ShapedLine, TextRun, Window};
use meow_core::{
    TokenKind,
    utf8::clamp_char_boundary,
    word_occurrences::{find_visible_occurrences, word_at_cursor},
};

/// Compute the visible word-under-cursor occurrences for the active buffer,
/// or empty when the cursor has no word, the buffer is large, find/replace is
/// open, or a selection is present.
pub(crate) fn compute_word_occurrences(view: &EditorView) -> Vec<(usize, usize, usize)> {
    let Some(buf) = view.session.workspace.active_buffer() else {
        return Vec::new();
    };
    let pos = buf.cursor_position();
    let line = buf.line_str(pos.line).unwrap_or_default();
    let word = match word_at_cursor(&line, pos.col) {
        Some((w, _, _)) => w,
        None => return Vec::new(),
    };
    let lines: Vec<String> = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect();
    let borrowed: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
    find_visible_occurrences(&borrowed, word, 200)
}

/// Return the set of logical line indices that are folded/collapsed for the
/// given buffer, so the canvas can skip rendering them.
pub(crate) fn collapsed_lines_for(view: &mut EditorView, buf_id: usize) -> HashSet<usize> {
    let mut hs = HashSet::new();
    if let Some(ranges) = view.active_fold_ranges() {
        let state = view.folds.state_for(buf_id);
        for r in &ranges {
            if state.collapsed.contains(&r.start_line) {
                for ln in (r.start_line + 1)..r.end_line {
                    hs.insert(ln);
                }
            }
        }
    }
    hs
}

/// Build the `ShapedLine` vector for every visual row, applying syntax runs
/// and consulting the shaped-line cache.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_shaped_lines(
    window: &mut Window,
    visual_rows: &[CanvasRow],
    s: &BufferSnapshot,
    font_size: f32,
    font: &Font,
    theme: &crate::theme::Theme,
    cache: &mut ShapedLineCache,
) -> Vec<ShapedLine> {
    let mut shaped_lines: Vec<ShapedLine> = Vec::with_capacity(visual_rows.len());
    for row in visual_rows.iter() {
        let mut runs: Vec<TextRun> = Vec::new();
        let mut last_end = 0;
        for span in &row.spans {
            let start = clamp_char_boundary(&row.text, span.start_byte);
            let end = clamp_char_boundary(&row.text, span.end_byte);
            if start > last_end {
                runs.push(canvas_text::make_run(
                    &row.text[last_end..start],
                    font,
                    theme.foreground,
                    false,
                    false,
                ));
            }
            if end > start {
                runs.push(canvas_text::make_run(
                    &row.text[start..end],
                    font,
                    theme.syntax_color(span.kind),
                    span.kind == TokenKind::Comment,
                    false,
                ));
            }
            last_end = end;
        }
        if last_end < row.text.len() {
            runs.push(canvas_text::make_run(
                &row.text[last_end..],
                font,
                theme.foreground,
                false,
                false,
            ));
        }
        let theme_sig =
            theme.foreground ^ theme.accent.rotate_left(7) ^ theme.background.rotate_left(13);
        shaped_lines.push(cache.get_or_shape(
            window,
            s.buffer_id,
            s.revision,
            row.logical_line,
            row.start_char,
            row.end_char,
            &row.text,
            &runs,
            gpui::px(font_size),
            theme_sig,
        ));
    }
    shaped_lines
}
