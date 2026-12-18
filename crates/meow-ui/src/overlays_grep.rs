use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::{grep::GrepMatch, workspace::Workspace};

use crate::icons::{render_file_icon, search_icon};
use crate::modal_shell::{
    close_modal, modal_card, modal_footer, modal_list, modal_row, modal_shell, query_text_div,
    result_count_badge, search_header,
};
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
    let selected = grep.selected;
    let selected_match = grep.matches.get(selected);
    let match_count = grep.matches.len();

    // Preview pane: ±5 lines around the selected match.
    let preview = selected_match.and_then(|m| {
        std::fs::read_to_string(&m.path).ok().map(|text| {
            let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
            let start = m.line_num.saturating_sub(5);
            let end = (m.line_num + 6).min(lines.len());
            (start, lines[start..end].to_vec(), m)
        })
    });

    let root_dir = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));

    let rows = grep.matches.iter().enumerate().take(18).map(|(i, m)| {
        let is_sel = i == selected;
        let rel = m
            .path
            .strip_prefix(root_dir)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| m.path.to_string_lossy().to_string());
        let mut el = modal_row(theme, is_sel)
            .px(px(SPACE_MD))
            .py(px(SPACE_XS))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_MD))
            .text_xs()
            .child(if is_sel {
                "▸ ".to_string()
            } else {
                "  ".to_string()
            })
            // 12px file icon — `selected = false` so it stays visible (mint)
            // on the dark selected row instead of dark ink on dark ink.
            .child(render_file_icon(
                m.path.to_str().unwrap_or("file"),
                12.0,
                false,
                theme,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .mr(px(10.0))
                    .child(highlight_match(&m.line, &m.match_range, theme)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(10.0))
                    .text_color(if is_sel {
                        gpui::rgb(theme.fg_primary)
                    } else {
                        gpui::rgb(theme.gutter_fg)
                    })
                    .child(format!("{rel}:{}", m.line_num + 1)),
            );
        if is_sel {
            el = el
                .bg(Background::from(gpui::rgb(theme.search_match)))
                .border_l(px(2.0))
                .border_color(gpui::rgb(theme.accent));
        }
        let path = m.path.clone();
        let line = m.line_num;
        let col = m.col;
        el.id(("grep-row", i)).on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.open_file_at(path.clone(), line, col, cx);
                cx.stop_propagation();
            }),
        )
    });

    let card = modal_card(theme, true)
        .child(
            // Uniform search header: real search icon + query + count badge.
            search_header(
                theme,
                div().child(search_icon(14.0, theme.fg_muted)),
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
                .child(
                    // Preview pane: highlighted match line. Left/right padding
                    // set separately — a later `.px()` would have silently
                    // overwritten `.pr()`.
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .min_w_0()
                        .pl(px(12.0))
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
                                            rel_path_as(m, Some(root_dir)),
                                            m.col + 1
                                        )),
                                );
                                for (j, line) in lines.iter().enumerate() {
                                    let line_num = start + j;
                                    let is_match = line_num == m.line_num;
                                    // The line-number gutter never shrinks;
                                    // the code text is the flexible, clamping
                                    // child (`flex_1`/`min_w_0`/ellipsis) so
                                    // long lines can't push the pane wide.
                                    let content = if is_match {
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(highlight_match(line, &m.match_range, theme))
                                    } else {
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .overflow_x_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .child(line.clone())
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
                                    out.push(el);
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
                        }),
                ),
        )
        .child(
            // Uniform footer bar.
            modal_footer(theme, div().child("↑↓ navigate  •  ↵ open  •  Esc close")),
        );

    modal_shell(cx, card, |this, cx| {
        close_modal(this, cx);
    })
}

/// Highlight the matched substring within a line, rendering the match in bold
/// accent color and the rest in the default foreground.
fn highlight_match(line: &str, range: &(usize, usize), theme: &Theme) -> Div {
    let (start, end) = *range;
    let mut row = div().flex().flex_row().items_center();
    if start > 0 {
        row = row.child(
            div()
                .text_color(gpui::rgb(theme.row_file))
                .child(line[..start].to_string()),
        );
    }
    row = row.child(
        div()
            .text_color(gpui::rgb(theme.accent))
            .font_weight(FontWeight::BOLD)
            .child(line[start..end].to_string()),
    );
    if end < line.len() {
        row = row.child(
            div()
                .text_color(gpui::rgb(theme.row_file))
                .child(line[end..].to_string()),
        );
    }
    row
}

/// Relative path of a match for display, falling back to the full path.
fn rel_path_as(m: &GrepMatch, root_dir: Option<&std::path::Path>) -> String {
    m.path
        .strip_prefix(root_dir.unwrap_or(std::path::Path::new("")))
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| m.path.to_string_lossy().to_string())
}
