//! Sticky Scroll header strip pinned at the top of the editor canvas.
//!
//! When `settings_sticky_scroll` is `true` and the user has scrolled past a
//! scope declaration, up to 3 enclosing parent scope header lines (e.g.
//! `impl EditorView {`) are rendered in a sharp `0px`-corner strip directly at
//! the top of the editor canvas, above the scrolled code body.
//!
//! All styling comes from `theme.*` tokens — zero hardcoded hex/RGB colors.
//! The strip is positioned absolutely over the canvas so it never displaces
//! the scrolled text; the canvas hit-test subtracts the strip height so
//! clicks land on the correct buffer line.

use crate::canvas::canvas_painting;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled,
    div, px,
};
use meow_engine::sticky_scroll::compute_scope_stack;

/// Total height of the sticky strip for `n` pinned rows.
pub(crate) fn sticky_strip_height(pinned_rows: usize, line_height: f32) -> f32 {
    pinned_rows as f32 * line_height
}

/// Render the sticky header strip, or an empty `div` when sticky scroll is
/// disabled, there are no pinned headers, or there is no active buffer.
///
/// The returned `div` is absolutely positioned at the top of the editor canvas
/// (caller must place it inside a `relative` container whose top edge is the
/// canvas origin). Each pinned header is one line tall, right-aligned line
/// number on the left, scope header text styled with theme syntax colors.
///
/// Also records `view.sticky_header_lines` and `view.sticky_header_h` so
/// mouse hit-testing can subtract the strip height and map clicks to the
/// correct buffer line.
pub(crate) fn render_sticky_headers(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    line_height: f32,
    gutter_w: f32,
) -> Div {
    view.sticky_header_lines.clear();
    view.sticky_header_h = 0.0;

    if !view.settings_sticky_scroll || crate::view::view_status_meta::active_buffer_large(view) {
        return div();
    }
    let Some(buf) = view.session.workspace.active_buffer() else {
        return div();
    };
    let top_line = view.session.workspace.scroll_top;
    let line_count = buf.line_count();
    if top_line == 0 || line_count == 0 {
        return div();
    }
    let lines: Vec<String> = (0..line_count)
        .filter_map(|i| buf.line_str(i))
        .map(|s| s.to_string())
        .collect();
    let stack = compute_scope_stack(&lines, top_line);
    if stack.headers.is_empty() {
        return div();
    }

    view.sticky_header_lines = stack.headers.iter().map(|h| h.line).collect();
    let strip_h = sticky_strip_height(stack.headers.len(), line_height);
    view.sticky_header_h = strip_h;

    // Paint each pinned header as its own absolutely-positioned row so click
    // hit-testing can map a y-offset to a specific buffer line.
    let mut rows: Vec<Div> = Vec::new();
    for (idx, header) in stack.headers.iter().enumerate() {
        let top = px(idx as f32 * line_height);
        let target_line = header.line;
        let row = div()
            .absolute()
            .left(px(0.0))
            .top(top)
            .w_full()
            .h(px(line_height))
            .flex()
            .flex_row()
            .items_center()
            .px(px(SPACE_XS))
            .text_size(px(TEXT_MICRO))
            .font_family(theme.code_font.clone())
            .text_color(gpui::rgb(theme.fg_primary))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_b_1()
            .border_color(gpui::rgb(theme.border))
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    mut_cx.stop_propagation();
                    let Some(buf) = this.session.workspace.active_buffer_mut() else {
                        return;
                    };
                    let clamped = buf.clamp_pos(
                        meow_core::Position {
                            line: target_line,
                            col: 0,
                        },
                        true,
                    );
                    buf.set_cursor_position(clamped);
                    this.session.selection = meow_core::Selection::caret(clamped);
                    this.session.vim.mode = meow_core::Mode::Normal;
                    mut_cx.notify();
                }),
            )
            .child(
                div()
                    .w(px(gutter_w))
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_line_number))
                    .child(format!("{:>4}", header.line + 1)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(SharedString::from(header.text.clone())),
            );
        rows.push(row);
    }

    div()
        .absolute()
        .left(px(0.0))
        .top(px(0.0))
        .w_full()
        .h(px(strip_h))
        .overflow_hidden()
        .children(rows)
}

/// Wrap the editor canvas pane with the sticky-scroll header strip pinned at
/// the canvas top. Returns the stacked `flex_col` container so `view_canvas`
/// stays under the file-size cap.
pub(crate) fn wrap_with_sticky_headers(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    line_height: f32,
    canvas_pane: Div,
) -> Div {
    let sticky_strip = render_sticky_headers(
        view,
        cx,
        theme,
        line_height,
        canvas_painting::LINE_NUMBER_WIDTH,
    );
    let sticky_h = view.sticky_header_h;

    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .w_full()
        .when(sticky_h > 0.0, |this| this.child(sticky_strip))
        .child(canvas_pane)
}
