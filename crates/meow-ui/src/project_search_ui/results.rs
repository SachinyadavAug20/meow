//! Rendering for Project Search result groups (files, match lines, highlighted
//! spans). Extracted from `view.rs` to keep both files under the 300 LOC cap.

use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, div, px};

use crate::project_search_ui::state::ProjectSearchState;
use crate::theme::Theme;
use crate::tokens::TEXT_CHROME;
use crate::view::EditorView;
use meow_engine::project_search::FileMatch;
use meow_engine::project_search::matcher::LineMatch;

/// Render the scrollable results list (or an empty state when there are no
// files).
pub(crate) fn render_results(
    view: &EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let state = &view.project_search;
    let files = &state.results.files;

    if files.is_empty() {
        return render_empty(state, theme);
    }

    let mut rows = div().flex().flex_col().gap(px(2.0));
    for file in files {
        let match_count: usize = file.line_matches.iter().map(|m| m.spans.len()).sum();
        rows = rows.child(render_file_group(view, file, match_count, theme, cx));
    }
    div()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .px(px(crate::tokens::SPACE_SM))
        .py(px(4.0))
        .gap(px(2.0))
        .child(rows)
}

/// Render one file result group: clickable header + the first few match lines.
fn render_file_group(
    _view: &EditorView,
    file: &FileMatch,
    match_count: usize,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let rel = &file.rel_path;
    // Capture jump targets as owned data so the click listener is 'static.
    let jump_path = file.path.clone();
    let jump_line = file.line_matches.first().map(|m| m.line_num).unwrap_or(0);
    let jump_col = file
        .line_matches
        .first()
        .and_then(|m| m.spans.first().map(|s| s.start))
        .unwrap_or(0);

    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            // File header row: name + match count badge, clickable to jump to first match.
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(6.0))
                .py(px(5.0))
                .bg(Background::from(gpui::rgb(theme.bg_hover)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .cursor_pointer()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .min_w_0()
                        .overflow_hidden()
                        .text_size(px(TEXT_CHROME))
                        .text_color(gpui::rgb(theme.foreground))
                        .child(rel.to_string()),
                )
                .child(
                    div()
                        .text_size(px(crate::tokens::TEXT_MICRO))
                        .text_color(gpui::rgb(theme.accent))
                        .child(format!("{match_count} matches")),
                )
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.open_file_at(jump_path.clone(), jump_line, jump_col, mut_cx);
                        mut_cx.notify();
                    }),
                ),
        )
        .child(
            // Match lines.
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .px(px(18.0))
                .py(px(3.0))
                .children(
                    file.line_matches
                        .iter()
                        .take(5)
                        .map(|m| render_match_line(m, theme)),
                ),
        )
}

/// Render a single match line with highlighted match spans.
fn render_match_line(m: &LineMatch, theme: &Theme) -> Div {
    let mut line_div = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(4.0))
        .py(px(2.0))
        .text_size(px(crate::tokens::TEXT_MICRO))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(format!("{:>4}  ", m.line_num + 1));

    let mut last = 0;
    for span in &m.spans {
        if span.start > last {
            line_div = line_div.child(
                div()
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child(m.line[last..span.start].to_string()),
            );
        }
        line_div = line_div.child(
            div()
                .bg(Background::from(gpui::rgb(theme.bg_search_match)))
                .text_color(gpui::rgb(theme.foreground))
                .child(m.line[span.start..span.end].to_string()),
        );
        last = span.end;
    }
    if last < m.line.len() {
        line_div = line_div.child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(m.line[last..].to_string()),
        );
    }
    line_div
}

/// Render the empty-state / error message when there are no results.
pub(crate) fn render_empty(state: &ProjectSearchState, theme: &Theme) -> Div {
    let msg = if let Some(err) = &state.error {
        err.to_string()
    } else if state.query.is_empty() {
        "Type a query to search the workspace".to_string()
    } else {
        "No matches".to_string()
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .min_h_0()
        .px(px(crate::tokens::SPACE_LG))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(msg)
}
