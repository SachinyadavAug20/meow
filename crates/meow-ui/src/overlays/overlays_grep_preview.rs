//! Live Grep preview pane rendering: syntax-colored context lines around the
//! selected match, with the exact matched substring boxed in `search_current`.
//! Split out of `overlays_grep.rs` to stay under the 300 LOC cap.

use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::language::Language;
use meow_core::syntax::{HighlightSpan, NativeHighlighter, SyntaxHighlighter};
use meow_core::utf8::clamp_char_boundary;
use meow_engine::grep::GrepMatch;
use std::io::BufRead;
use std::path::Path;

use crate::icons::render_file_icon;
use crate::overlays::overlays_grep_rows::rel_path;
use crate::overlays::overlays_grep_snippet::truncate_preview_line;
use crate::theme::Theme;
use crate::tokens::{ICON_MD, SPACE_LG, SPACE_MD, SPACE_XS};

/// Read lines `[start, end)` from `path` without loading the whole file into
/// RAM, caching by `(path, start, end, match_line)` so cursor blink and hover
/// frames never re-open files on disk.
pub(crate) fn read_preview_lines(
    path: &Path,
    start: usize,
    end: usize,
    match_line: &str,
) -> Option<Vec<String>> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;
    type Key = (PathBuf, usize, usize, String);
    thread_local! {
        static CACHE: RefCell<HashMap<Key, Option<Vec<String>>>> = RefCell::new(HashMap::new());
    }
    let key = (path.to_path_buf(), start, end, match_line.to_string());
    CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(hit) = cache.get(&key) {
            return hit.clone();
        }
        let fetched = (|| {
            let file = std::fs::File::open(path).ok()?;
            let reader = std::io::BufReader::new(file);
            let mut lines = Vec::new();
            for (i, line) in reader.lines().enumerate() {
                if i >= end {
                    break;
                }
                if i >= start {
                    lines.push(line.ok()?);
                }
            }
            Some(lines)
        })();
        if cache.len() >= 64 {
            cache.clear();
        }
        cache.insert(key, fetched.clone());
        fetched
    })
}

/// Cached workspace-replace match summary so Live Grep replace mode doesn't
/// re-walk the entire workspace on idle frames or cursor blinks.
pub(crate) fn cached_replace_preview(
    root_dir: &Path,
    query: &str,
    match_count: usize,
) -> meow_engine::workspace_replace::ReplacePreview {
    use std::cell::RefCell;
    use std::path::PathBuf;
    type Slot = Option<(
        PathBuf,
        String,
        usize,
        meow_engine::workspace_replace::ReplacePreview,
    )>;
    thread_local! {
        static REPLACE_CACHE: RefCell<Slot> = const { RefCell::new(None) };
    }
    REPLACE_CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some((r, q, n, prev)) = slot.as_ref()
            && r == root_dir
            && q == query
            && *n == match_count
        {
            return prev.clone();
        }
        let prev = meow_engine::workspace_replace::preview_workspace_replace(root_dir, query, true);
        *slot = Some((
            root_dir.to_path_buf(),
            query.to_string(),
            match_count,
            prev.clone(),
        ));
        prev
    })
}

/// Right preview pane: the full relative path in the header (so the row list
/// only needs `basename:line`) plus ±5 lines of context around the match.
pub(crate) fn preview_pane(
    preview: Option<(usize, Vec<String>, &GrepMatch)>,
    root_dir: &std::path::Path,
    theme: &Theme,
) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .min_w_0()
        .w_full()
        .flex()
        .flex_col()
        .children(match preview {
            Some((start, lines, m)) => {
                let rel = rel_path(m, root_dir);
                let mut out: Vec<Div> = Vec::new();
                // Sub-header bar: file icon + truncated path on the left,
                // `Ln X, Col Y` badge on the right.
                out.push(
                    div()
                        .h(px(28.0))
                        .px(px(SPACE_MD))
                        .bg(Background::from(gpui::rgb(theme.bg_panel)))
                        .border_b_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .child(
                                    div()
                                        .w(px(ICON_MD))
                                        .h(px(ICON_MD))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .flex_shrink_0()
                                        .child(render_file_icon(
                                            m.path.to_str().unwrap_or("file"),
                                            ICON_MD,
                                            false,
                                            theme,
                                        )),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .text_color(gpui::rgb(theme.fg_primary))
                                        .text_size(px(13.0))
                                        .child(truncate_preview_line(&rel, 52)),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("Ln {}, Col {}", m.line_num + 1, m.col + 1)),
                        ),
                );
                for (j, line) in lines.iter().enumerate() {
                    out.push(context_line(start + j, line, m, theme));
                }
                out
            }
            None => vec![
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(SPACE_MD))
                    .text_xs()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("No match selected"),
            ],
        })
}

/// One context line in the preview pane: fixed line-number gutter + clamping
/// code text. The matching line gets a full-row `theme.active_line` wash plus
/// an accent bar, and the exact matched substring is boxed in `theme.search_current`
/// with bold contrast text. Every line is syntax-colored via
/// `meow_core::NativeHighlighter` so code previews match the active theme.
pub(crate) fn context_line(line_num: usize, line: &str, m: &GrepMatch, theme: &Theme) -> Div {
    let is_match = line_num == m.line_num;
    let lang = Language::from_path(&m.path);
    let spans = NativeHighlighter::new().highlight_line(lang, line);

    let content = render_highlighted_line(line, &spans, theme, is_match.then_some(m.match_range))
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis();

    let mut el = div()
        .min_w_0()
        .overflow_x_hidden()
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(SPACE_LG))
        .text_xs()
        .child(
            div()
                .w(px(36.0))
                .flex_shrink_0()
                .flex()
                .justify_end()
                .pr(px(10.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(format!("{:>4}  ", line_num + 1)),
        )
        .child(content);
    if is_match {
        el = el
            .bg(Background::from(gpui::rgb(theme.active_line)))
            .border_l(px(2.0))
            .border_color(gpui::rgb(theme.accent));
    }
    el
}

/// Render a line of text with syntax highlight spans.
///
/// The line is split into segments on the spans' UTF-8-safe byte boundaries and
/// each segment is painted with its token's theme color. When `match_range` is
/// `Some`, the overlapping segment is boxed in a crisp `theme.search_current`
/// background with bold `accent_fg()` text so the match pops on the active line.
fn render_highlighted_line(
    line: &str,
    spans: &[HighlightSpan],
    theme: &Theme,
    match_range: Option<(usize, usize)>,
) -> Div {
    let mut row = div().flex().flex_row().items_center();
    let mut last_end = 0usize;
    for span in spans {
        let start = clamp_char_boundary(line, span.start_byte);
        let end = clamp_char_boundary(line, span.end_byte).max(start);
        if end <= last_end {
            continue;
        }
        // Plain text preceding this token.
        if start > last_end {
            row = row.child(plain_text_segment(&line[last_end..start], theme));
        }
        let segment = &line[start..end];
        let in_match = match_range
            .map(|(ms, me)| start < me && end > ms)
            .unwrap_or(false);
        if in_match {
            row = row.child(
                div()
                    .bg(Background::from(gpui::rgb(theme.search_current)))
                    .text_color(gpui::rgb(theme.accent_fg()))
                    .font_weight(FontWeight::BOLD)
                    .px(px(1.0))
                    .child(segment.to_string()),
            );
        } else {
            row = row.child(
                div()
                    .text_color(gpui::rgb(theme.syntax_color(span.kind)))
                    .child(segment.to_string()),
            );
        }
        last_end = end;
    }
    if last_end < line.len() {
        row = row.child(plain_text_segment(&line[last_end..], theme));
    }
    row
}

/// One unstyled plain-text segment, rendered in the theme foreground color.
fn plain_text_segment(text: &str, theme: &Theme) -> Div {
    if text.is_empty() {
        return div();
    }
    div()
        .text_color(gpui::rgb(theme.foreground))
        .child(text.to_string())
}
