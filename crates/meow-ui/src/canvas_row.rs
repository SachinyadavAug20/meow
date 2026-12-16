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
