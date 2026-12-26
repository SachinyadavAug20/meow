//! Live Grep modal: centered `860×520px` split-pane with result rows and a
//! syntax-colored preview pane. Split the preview rendering into
//! `overlays_grep_preview` to keep this file under the 300 LOC cap.

use gpui::{
    Div, InteractiveElement, ParentElement, ScrollHandle, StatefulInteractiveElement, Styled, div,
    px,
};
use meow_engine::workspace::Workspace;

use crate::icons::search_icon;
use crate::modal_shell::{
    close_modal, leading_icon, modal_list, picker_count_badge, query_text_div, search_header,
};
use crate::overlays_grep_preview::{preview_pane, read_preview_lines};
use crate::overlays_grep_replace::render_replace_row;
use crate::overlays_grep_rows::build_rows;
use crate::picker_shell::{modal_sheet, render_picker_footer, sheet_card};
use crate::theme::Theme;
use crate::tokens::PICKER_LIST_H;
use crate::view::EditorView;
use meow_engine::workspace_replace::ReplacePreview;

/// Centered live-grep modal (`860×520px`) with dimmed backdrop.
///
/// Uses the unified modal shell: dimmed backdrop, crisp elevated split-pane
/// card, uniform search header, uniform list rows, right preview pane, compact
/// footer.
pub fn render_grep(
    grep: Option<&meow_engine::grep::LiveGrep>,
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    _is_searching: bool,
    scroll_handle: &ScrollHandle,
    grep_replace: Option<&str>,
) -> Div {
    let empty_grep = meow_engine::grep::LiveGrep::new(std::path::Path::new(""));
    let grep = grep.unwrap_or(&empty_grep);
    let match_count = grep.matches.len();

    let grep_replace_open = grep_replace.is_some();
    let grep_replace_query = grep_replace.unwrap_or("");

    // Replace preview: count matches of the find query across the workspace.
    let replace_preview = if grep_replace_open && !grep.query.is_empty() {
        let root_dir = workspace
            .root_dir
            .as_deref()
            .unwrap_or(std::path::Path::new(""));
        meow_engine::workspace_replace::preview_workspace_replace(root_dir, &grep.query, true)
    } else {
        ReplacePreview::default()
    };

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
                Some(picker_count_badge(
                    grep.selected,
                    match_count,
                    "matches",
                    theme.fg_muted,
                )),
            ),
        )
        // Replace input row: shown only when Ctrl+Shift+H replace mode is on.
        .child(
            if let Some(replace_row) = render_replace_row(
                grep_replace_open,
                false, // replace_focused — updated via key handling
                grep_replace_query,
                theme,
                cx,
                &replace_preview,
            ) {
                replace_row
            } else {
                div()
            },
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
