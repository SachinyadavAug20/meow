use gpui::{
    Div, InteractiveElement, ParentElement, ScrollHandle, StatefulInteractiveElement, Styled, div,
    px,
};
use meow_engine::workspace::Workspace;

use crate::icons::search_icon;
use crate::modal_shell::{
    close_modal, leading_icon, modal_card, modal_footer, modal_list, modal_shell, query_text_div,
    result_count_badge, search_header,
};
use crate::overlays_grep_rows::build_rows;
use crate::theme::Theme;
use crate::tokens::{SPACE_LG, SPACE_MD, SPACE_XS};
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
    is_searching: bool,
    scroll_handle: &ScrollHandle,
) -> Div {
    let empty_grep = meow_engine::grep::LiveGrep::new(std::path::Path::new(""));
    let grep = grep.unwrap_or(&empty_grep);
    let match_count = grep.matches.len();

    // Preview pane: ±5 lines around the selected match.
    let preview = grep.matches.get(grep.selected).and_then(|m| {
        std::fs::read_to_string(&m.path).ok().map(|text| {
            let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
            let start = m.line_num.saturating_sub(5).min(lines.len());
            let end = (m.line_num + 6).min(lines.len()).max(start);
            (start, lines[start..end].to_vec(), m)
        })
    });

    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));

    let rows = build_rows(grep, root_dir, theme, cx);

    let card = modal_card(theme, true)
        .child(
            // Uniform search header: real search icon + query + count badge.
            search_header(
                theme,
                leading_icon(search_icon(14.0, theme.accent)),
                query_text_div(theme, &grep.query, "Grep workspace…"),
                Some(result_count_badge(
                    match_count,
                    if is_searching {
                        "matches (searching…)"
                    } else {
                        "matches"
                    },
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
                        .border_r_1()
                        .border_color(gpui::rgb(theme.border))
                        .min_h_0()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .child(
                            modal_list(rows)
                                .id("grep-list")
                                .overflow_y_scroll()
                                .track_scroll(scroll_handle),
                        ),
                )
                .child(preview_pane(preview, root_dir, theme)),
        )
        .child(
            // Uniform footer bar.
            modal_footer(theme, div().child("↑↓ navigate  ·  ↵ open  ·  Esc close")),
        );

    modal_shell(cx, card, |this, cx| {
        close_modal(this, cx);
    })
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
        // Left/right padding set separately — a later `.px()` would have
        // silently overwritten `.pr()`.
        .pl(px(SPACE_LG))
        .pr(px(14.0))
        .children(match preview {
            Some((start, lines, m)) => {
                let mut out: Vec<Div> = Vec::new();
                out.push(
                    div()
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_xs()
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(format!(
                            "{} (match at col {})",
                            crate::overlays_grep_rows::rel_path(m, root_dir),
                            m.col + 1
                        )),
                );
                for (j, line) in lines.iter().enumerate() {
                    out.push(context_line(start + j, line, m, theme));
                }
                out
            }
            None => vec![
                div()
                    .px(px(SPACE_MD))
                    .py(px(SPACE_XS))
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
    // The line-number gutter never shrinks; the code text is the flexible,
    // clamping child (`flex_1`/`min_w_0`/ellipsis) so long lines can't push
    // the pane wide.
    let content = if is_match {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(crate::overlays_grep_rows::highlight_match(
                line,
                &m.match_range,
                theme,
                false,
            ))
    } else {
        div()
            .flex_1()
            .min_w_0()
            .overflow_x_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(line.to_string())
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
                .flex_shrink_0()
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
