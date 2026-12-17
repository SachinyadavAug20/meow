use meow_core::HighlightSpan;
use meow_core::wrap;
use meow_core::wrap_words::wrap_line_words;

/// One visual (wrapped) row to paint: a segment of a logical line.
#[derive(Clone, Debug)]
pub struct CanvasRow {
    pub logical_line: usize,
    /// Char index within the logical line where this segment begins.
    pub start_char: usize,
    /// Char index (exclusive) where this segment ends.
    pub end_char: usize,
    /// The segment text, already sliced to `[start_char, end_char)`.
    pub text: String,
    /// Syntax highlight spans, byte offsets relative to `text`.
    pub spans: Vec<HighlightSpan>,
    /// `true` for the first segment — this row paints the line number
    /// (Neovim behavior: continuation rows leave the gutter blank).
    pub is_first_segment: bool,
}

/// Clip syntax spans (byte offsets within the full line) to a segment's byte
/// range `[b_start, b_end)`, returning segment-relative offsets.
pub fn clip_spans_to_segment(
    spans: &[HighlightSpan],
    b_start: usize,
    b_end: usize,
) -> Vec<HighlightSpan> {
    let mut out = Vec::new();
    for span in spans {
        let s = span.start_byte.max(b_start);
        let e = span.end_byte.min(b_end);
        if s < e {
            out.push(HighlightSpan {
                start_byte: s - b_start,
                end_byte: e - b_start,
                kind: span.kind,
            });
        }
    }
    out
}

/// Expand highlighted logical lines into visual (wrapped) rows, one `CanvasRow`
/// per screen row. When `wrap` is on each logical line is split into segments of
/// at most `max_cols` characters (soft wrap — nothing is clipped). When off
/// there is exactly one row per logical line, scrolled horizontally by
/// `effective_scroll_left`.
pub fn build_visual_rows(
    lines: &[(usize, String, Vec<HighlightSpan>)],
    wrap: bool,
    max_cols: usize,
    effective_scroll_left: usize,
) -> Vec<CanvasRow> {
    let mut visual_rows: Vec<CanvasRow> = Vec::new();
    for (row, text, spans) in lines {
        let char_count = text.chars().count();
        let segments: Vec<(usize, usize)> = if wrap {
            wrap_line_words(text, max_cols)
        } else if char_count > 0 && effective_scroll_left < char_count {
            vec![(effective_scroll_left, char_count)]
        } else {
            vec![(char_count, char_count)]
        };
        for (seg_i, (start_char, end_char)) in segments.iter().enumerate() {
            let is_first_segment = seg_i == 0;
            let b_start = wrap::char_to_byte(text, *start_char);
            let b_end = wrap::char_to_byte(text, *end_char);
            let seg_text = text[b_start..b_end].to_string();
            let seg_spans = clip_spans_to_segment(spans, b_start, b_end);
            visual_rows.push(CanvasRow {
                logical_line: *row,
                start_char: *start_char,
                end_char: *end_char,
                text: seg_text,
                spans: seg_spans,
                is_first_segment,
            });
        }
    }
    visual_rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Non-wrapped lines produce exactly one visual row per logical line, each
    /// the first segment, so gutter numbers read 1, 2, 3, 4 with no duplicate.
    #[test]
    fn build_visual_rows_non_wrapped_gutter_numbering() {
        let lines: Vec<(usize, String, Vec<HighlightSpan>)> = vec![
            (0, "alpha".to_string(), vec![]),
            (1, "bravo".to_string(), vec![]),
            (2, "charlie".to_string(), vec![]),
            (3, "delta".to_string(), vec![]),
        ];
        let rows = build_visual_rows(&lines, false, 0, 0);
        assert_eq!(rows.len(), 4);
        // One row per logical line, all first segments.
        let logical: Vec<usize> = rows.iter().map(|r| r.logical_line).collect();
        assert_eq!(logical, vec![0, 1, 2, 3]);
        assert!(rows.iter().all(|r| r.is_first_segment));
        // Gutter numbers (logical_line + 1) read strictly 1, 2, 3, 4.
        let numbers: Vec<String> = rows
            .iter()
            .filter(|r| r.is_first_segment)
            .map(|r| format!("{}", r.logical_line + 1))
            .collect();
        assert_eq!(numbers, vec!["1", "2", "3", "4"]);
    }

    /// Wrapped continuation rows leave the gutter blank: only the first segment
    /// of a logical line reports a line number.
    #[test]
    fn build_visual_rows_wrapped_continuation_blank_gutter() {
        let lines: Vec<(usize, String, Vec<HighlightSpan>)> = vec![(
            0,
            "this is a long logical line that wraps".to_string(),
            vec![],
        )];
        let rows = build_visual_rows(&lines, true, 10, 0);
        assert!(rows.len() > 1, "expected wrapping to produce multiple rows");
        // Only the first segment paints a line number; continuations are blank.
        assert!(rows[0].is_first_segment);
        assert!(rows.iter().skip(1).all(|r| !r.is_first_segment));
        // All rows belong to logical line 0.
        assert!(rows.iter().all(|r| r.logical_line == 0));
        // Gutter numbers: exactly one entry, "1".
        let numbers: Vec<String> = rows
            .iter()
            .filter(|r| r.is_first_segment)
            .map(|r| format!("{}", r.logical_line + 1))
            .collect();
        assert_eq!(numbers, vec!["1"]);
    }
}
