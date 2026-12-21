use gpui::{
    Background, Div, FontWeight, InteractiveElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::workspace::Workspace;
use std::io::BufRead;
use std::path::Path;

use crate::icons::search_icon;
use crate::modal_shell::{
    close_modal, leading_icon, modal_list, query_text_div, result_count_badge, search_header,
};
use crate::overlays_grep_rows::{build_rows, rel_path, truncate_preview_line};
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::{ICON_MD, PICKER_LIST_H, SPACE_LG, SPACE_MD, SPACE_XS};
use crate::view::EditorView;

/// Centered live-grep modal (`860×520px`) with dimmed backdrop.
///
/// Uses the unified modal shell: dimmed backdrop, crisp elevated split-pane
/// card, uniform search header, uniform list rows, right preview pane, compact
/// footer.
pub fn render_grep(
    _window: &gpui::Window,
    grep: Option<&meow_engine::grep::LiveGrep>,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    _is_searching: bool,
    scroll_handle: &ScrollHandle,
) -> Div {
    let empty_grep = meow_engine::grep::LiveGrep::new(std::path::Path::new(""));
    let grep = grep.unwrap_or(&empty_grep);
    let match_count = grep.matches.len();

    // Preview pane: ±5 lines around the selected match.
    // Reads only the needed lines from disk (bounded) instead of the whole
    // file, so cursor/hover redraws don't thrash disk I/O or OOM on large files.
    let preview = grep.matches.get(grep.selected).and_then(|m| {
        let start = m.line_num.saturating_sub(5);
        let end = m.line_num + 6;
        read_preview_lines(&m.path, start, end).map(|lines| (start, lines, m))
    });

    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));

    let rows = build_rows(grep, root_dir, theme, cx);

    let card = sheet_card(theme, true)
        .child(
            // Uniform search header: real search icon + query + count badge.
            search_header(
                theme,
                leading_icon(search_icon(14.0, theme.accent)),
                query_text_div(theme, &grep.query, "Grep workspace…"),
                Some(result_count_badge(
                    grep.selected + 1,
                    &format!("/ {match_count} matches"),
                    theme.fg_muted,
                )),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_row()
                .child(
                    // Results list: fixed 380px left pane. `flex_shrink_0`
                    // (instead of the old `flex_1`) keeps the list from
                    // collapsing or fighting the preview pane for width.
                    div()
                        .w(px(380.0))
                        .flex_shrink_0()
                        // Single crisp 1px hairline center divider running
                        // uninterrupted from search bar bottom to footer top.
                        .border_r_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .min_h_0()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            modal_list(rows)
                                .id("grep-list")
                                .overflow_y_scroll()
                                .track_scroll(scroll_handle)
                                .h(px(PICKER_LIST_H)),
                        ),
                )
                .child(preview_pane(preview, root_dir, theme)),
        )
        .child(
            // Pinned picker footer with uniform bordered keycaps.
            render_picker_footer(
                theme,
                &[("↑↓", "navigate"), ("↵", "open"), ("Esc", "close")],
            ),
        );

    modal_sheet(cx, card, theme, |this, cx| {
        close_modal(this, cx);
    })
}

/// Read lines `[start, end)` from `path` without loading the whole file into
/// RAM. Stops reading after `end` lines, so large files are cheap to preview.
fn read_preview_lines(path: &Path, start: usize, end: usize) -> Option<Vec<String>> {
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
}

/// Right preview pane: the full relative path in the header (so the row list
/// only needs `basename:line`) plus ±5 lines of context around the match.
fn preview_pane(
    preview: Option<(usize, Vec<String>, &meow_engine::grep::GrepMatch)>,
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
                                        .child(crate::icons::render_file_icon(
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
/// code text. The matching line gets a soft accent wash and accent bar.
fn context_line(
    line_num: usize,
    line: &str,
    m: &meow_engine::grep::GrepMatch,
    theme: &Theme,
) -> Div {
    let is_match = line_num == m.line_num;
    // Truncate long preview lines so they never push the pane wide or clip
    // mid-character; right-side breathing room is preserved via `…`.
    let display_line = truncate_preview_line(line, 52);
    let content = if is_match {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(crate::overlays_grep_rows::highlight_match(
                &display_line,
                &m.match_range,
                theme,
                false,
            ))
    } else {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(display_line.to_string())
    };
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
        .text_color(gpui::rgb(theme.row_file))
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
            .bg(theme.accent_soft())
            .border_l(px(2.0))
            .border_color(gpui::rgb(theme.accent));
    }
    el
}
