#![allow(dead_code)]
//! Side-by-side (split) diff rendering for the Source Control diff view.
//!
//! Renders unified-diff content as paired old | new columns, tinting only the
//! changed tokens at intra-line granularity. Sharp `0px` grid, `theme.*`
//! tokens throughout, zero hardcoded hex colors.
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_MICRO};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_core::diff::LineDiff;
use meow_core::diff::split::{LineKind, SplitRow, align_split_rows, word_diff_pair};
/// Render one `@@` hunk header row spanning both columns.
pub(crate) fn hunk_header(line: &str, line_no: usize, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .w_full()
        .min_w_0()
        .px(px(SPACE_MD))
        .py(px(1.0))
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.fg_muted))
        .child(
            div()
                .w(px(22.0))
                .flex_shrink_0()
                .text_color(gpui::rgb(theme.fg_line_number))
                .child(format!("{line_no:>4}")),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(line.to_string()),
        )
}
/// Render one `---`/`+++`/`diff --git` file header row spanning both columns.
pub(crate) fn file_header(line: &str, line_no: usize, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .w_full()
        .min_w_0()
        .px(px(SPACE_MD))
        .py(px(1.0))
        .text_size(px(TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(
            div()
                .w(px(22.0))
                .flex_shrink_0()
                .text_color(gpui::rgb(theme.fg_line_number))
                .child(format!("{line_no:>4}")),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(line.to_string()),
        )
}
/// Which side of a paired modify row is being rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Old,
    New,
}
/// Render one split side-by-side row: old column | 1px divider | new column.
pub(crate) fn render_split_row(row: SplitRow, theme: &Theme, line_no: usize) -> Div {
    let SplitRow {
        old,
        new,
        paired_modify,
    } = row;
    let old_text = old.as_deref().unwrap_or("");
    let new_text = new.as_deref().unwrap_or("");
    let paired = paired_modify;
    let old_bg = if old_text.is_empty() {
        None
    } else {
        Some(theme.diff_del_bg)
    };
    let new_bg = if new_text.is_empty() {
        None
    } else {
        Some(theme.diff_add_bg)
    };
    // Word-level segments for paired modify rows (intra-line changed tokens).
    let segments: Option<LineDiff> =
        (paired && !old_text.is_empty() && !new_text.is_empty() && old_text != new_text)
            .then(|| word_diff_pair(old_text, new_text))
            .flatten();
    let mut left = div()
        .flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .px(px(SPACE_MD))
        .py(px(1.0))
        .text_size(px(TEXT_MICRO))
        .font_family(theme.code_font.clone());
    if let Some(bg) = old_bg {
        left = left.bg(Background::from(gpui::rgb(bg)));
    }
    left = left
        .child(
            div()
                .w(px(22.0))
                .flex_shrink_0()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_line_number))
                .child(format!("{line_no:>4}")),
        )
        .child(render_split_side(old_text, &segments, Side::Old, theme));
    let mut right = div()
        .flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .px(px(SPACE_MD))
        .py(px(1.0))
        .text_size(px(TEXT_MICRO))
        .font_family(theme.code_font.clone());
    if let Some(bg) = new_bg {
        right = right.bg(Background::from(gpui::rgb(bg)));
    }
    right = right
        .child(
            div()
                .w(px(22.0))
                .flex_shrink_0()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_line_number))
                .child(format!("{line_no:>4}")),
        )
        .child(render_split_side(new_text, &segments, Side::New, theme));
    div()
        .flex()
        .flex_row()
        .w_full()
        .min_w_0()
        .child(left)
        .child(
            div()
                .w(px(1.0))
                .flex_shrink_0()
                .bg(Background::from(gpui::rgb(theme.border))),
        )
        .child(right)
}

/// Render one side's text. For paired modify rows, applies word-level
/// segments so only changed tokens are tinted; equal text renders un-tinted on
/// both sides.
pub(crate) fn render_split_side(
    text: &str,
    segments: &Option<LineDiff>,
    side: Side,
    theme: &Theme,
) -> Div {
    // Non-paired or empty rows: flat tinted text.
    let Some(segments) = segments else {
        return flat_side(text, theme);
    };
    let mut content = div().flex_1().min_w_0();
    let mut byte_offset = 0usize;
    for seg in &segments.segments {
        // Segments carry parallel byte ranges over old and new; render the
        // slice relevant to this side.
        let (range, keep) = match seg.kind {
            meow_core::diff::DiffSegmentKind::Equal => {
                let r = byte_offset..byte_offset + seg.text.len();
                byte_offset += seg.text.len();
                (r, true)
            }
            meow_core::diff::DiffSegmentKind::Removed => match side {
                Side::Old => {
                    let r = byte_offset..byte_offset + seg.text.len();
                    byte_offset += seg.text.len();
                    (r, true)
                }
                Side::New => continue,
            },
            meow_core::diff::DiffSegmentKind::Added => match side {
                Side::New => {
                    let r = byte_offset..byte_offset + seg.text.len();
                    byte_offset += seg.text.len();
                    (r, true)
                }
                Side::Old => continue,
            },
        };
        let slice = text.get(range.clone()).unwrap_or(text);
        let tint = match seg.kind {
            meow_core::diff::DiffSegmentKind::Removed => Some(theme.diff_del_bg),
            meow_core::diff::DiffSegmentKind::Added => Some(theme.diff_add_bg),
            meow_core::diff::DiffSegmentKind::Equal => None,
        };
        let seg_div = div()
            .text_size(px(TEXT_MICRO))
            .font_family(theme.code_font.clone())
            .text_color(gpui::rgb(theme.fg_primary));
        let seg_div = if let Some(bg) = tint {
            seg_div.bg(Background::from(gpui::rgb(bg)))
        } else {
            seg_div
        };
        if keep {
            content = content.child(seg_div.child(slice.to_string()));
        }
    }
    content
}

/// Flat (non-word-diffed) side text.
fn flat_side(text: &str, theme: &Theme) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(if text.starts_with('-') || text.starts_with('+') {
            gpui::rgb(theme.fg_primary)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .child(text.to_string())
}

/// Render the full split diff: parse hunks and align content side-by-side.
pub(crate) fn render_split(diff: &str, theme: &Theme) -> Stateful<Div> {
    let lines: Vec<&str> = diff.lines().collect();
    let mut row_divs: Vec<Div> = Vec::new();
    let mut line_no: usize = 0;

    // Collect content lines of the current hunk (between `@@` headers) so we
    // can align them side-by-side hunk by hunk.
    let mut hunk: Vec<(LineKind, &str)> = Vec::new();
    let flush_hunk = |hunk: &mut Vec<(LineKind, &str)>,
                      row_divs: &mut Vec<Div>,
                      theme: &Theme,
                      line_no: &mut usize| {
        if hunk.is_empty() {
            return;
        }
        for row in align_split_rows(hunk) {
            *line_no += 1;
            row_divs.push(render_split_row(row, theme, *line_no));
        }
        hunk.clear();
    };

    for line in &lines {
        if line.starts_with("@@") {
            flush_hunk(&mut hunk, &mut row_divs, theme, &mut line_no);
            line_no += 1;
            row_divs.push(hunk_header(line, line_no, theme));
            continue;
        }
        if line.starts_with("diff --git") || line.starts_with("--- ") || line.starts_with("+++ ") {
            flush_hunk(&mut hunk, &mut row_divs, theme, &mut line_no);
            line_no += 1;
            row_divs.push(file_header(line, line_no, theme));
            continue;
        }
        // Content line: classify by prefix and strip it.
        let (kind, body) = if let Some(rest) = line.strip_prefix('-') {
            (LineKind::Remove, rest)
        } else if let Some(rest) = line.strip_prefix('+') {
            (LineKind::Add, rest)
        } else if let Some(rest) = line.strip_prefix(' ') {
            (LineKind::Context, rest)
        } else {
            (LineKind::Context, *line)
        };
        hunk.push((kind, body));
    }
    flush_hunk(&mut hunk, &mut row_divs, theme, &mut line_no);

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .id("git-diff-view")
        .overflow_y_scroll()
        .bg(Background::from(gpui::rgb(theme.background)))
        .children(row_divs)
}
