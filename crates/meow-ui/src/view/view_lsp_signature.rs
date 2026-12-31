//! Signature help overlay for the LSP intelliSense bar.
//! Split out of `view_lsp_overlays.rs` to keep both files under the 300 LOC cap.

use gpui::{Background, Div, ParentElement, Styled, div, px};

use crate::canvas::canvas_painting::{LEFT_PAD, TOP_PAD};
use crate::overlays::overlays_hover::{anchor_x_for_offset, editor_left_offset};
use crate::theme::Theme;
use crate::tokens::STATUS_BAR_H;
use crate::view::EditorView;
use crate::view::view_lsp_overlays::LayoutCtx;

/// Cursor screen anchor (top-left of the cell under the cursor).
///
/// Guards against frame-1 zero cell metrics so popups never collapse or render
/// off-screen on frame 1.
pub(crate) fn cursor_anchor(view: &EditorView, ctx: &LayoutCtx) -> (f32, f32) {
    let pos = view
        .get_buffer()
        .map(|b| b.cursor_position())
        .unwrap_or_default();
    let cell_w = if ctx.cell_w > 0.0 { ctx.cell_w } else { 8.4 };
    let cell_h = if ctx.cell_h > 0.0 { ctx.cell_h } else { 22.0 };
    let canvas_top = if ctx.canvas_top > 0.0 {
        ctx.canvas_top
    } else {
        44.0
    };
    let rel_line = pos.line.saturating_sub(view.session.workspace.scroll_top);
    let x = editor_left_offset(view) + ctx.gutter_w + LEFT_PAD + pos.col as f32 * cell_w;
    let y = canvas_top + TOP_PAD + rel_line as f32 * cell_h;
    (x, y)
}

/// Slim floating Signature Help bar anchored near the cursor.
///
/// The bar is sized to the remaining width to the window edge (with 12px right
/// padding) and the label is rendered `nowrap` so `-> bool` is never clipped
/// to `-> boo` on narrow windows.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_signature_help(
    view: &EditorView,
    theme: &Theme,
    cursor_x: f32,
    cursor_y: f32,
    win_w: f32,
    win_h: f32,
    canvas_top: f32,
    gutter_w: f32,
    left_offset: f32,
) -> Option<Div> {
    let sig = &view.session.completion_state.signature;
    if !sig.visible {
        return None;
    }
    let mut x = cursor_x;
    let y = cursor_y;
    // Anchor above the cursor line, clamped inside canvas bounds above status bar.
    const SIGNATURE_BAR_H: f32 = 34.0;
    let max_bottom = (win_h - crate::tokens::STATUS_BAR_H - 8.0).max(canvas_top + SIGNATURE_BAR_H);
    let mut y = (y - SIGNATURE_BAR_H - 6.0).max(canvas_top);
    if y + SIGNATURE_BAR_H > max_bottom {
        y = (max_bottom - SIGNATURE_BAR_H).max(canvas_top);
    }
    // Size the bar to the remaining width to the window edge (with 12px right
    // padding) and render the label nowrap so `-> bool` is never clipped to
    // `-> boo` on narrow windows.
    let right_pad = 12.0;
    let min_left = (left_offset + gutter_w).min((win_w - 240.0 - right_pad).max(8.0));
    let mut available_w = (win_w - x - right_pad)
        .max(240.0)
        .min((win_w - right_pad * 2.0).max(160.0));
    if x + available_w > win_w - right_pad {
        x = (win_w - available_w - right_pad).max(min_left);
        available_w = (win_w - x - right_pad).max(160.0);
    }
    let mut card = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(available_w))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .px(px(8.0))
        .py(px(4.0))
        .child(
            div()
                .whitespace_nowrap()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(sig.label.clone()),
        );
    if let Some(docs) = &sig.docs
        && !docs.is_empty()
    {
        card = card.child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(docs.clone()),
        );
    }
    Some(card)
}

/// Sharp `0px` rename prompt pre-filled with the identifier under the cursor.
///
/// Anchored below the cursor line and clamped inside canvas bounds so it never
/// overlaps the Signature Help bar above.
pub(crate) fn render_rename_prompt(
    view: &EditorView,
    theme: &Theme,
    ctx: LayoutCtx,
) -> Option<Div> {
    let rename = &view.session.completion_state.rename;
    if !rename.visible {
        return None;
    }
    let scroll_top = view.session.workspace.scroll_top;
    let rel_line = rename.line.saturating_sub(scroll_top);
    let left_offset = editor_left_offset(view);
    let raw_x = anchor_x_for_offset(left_offset, ctx.gutter_w, rename.col, ctx.cell_w);
    let x = raw_x.clamp(
        left_offset + 8.0,
        (ctx.win_w - 232.0).max(left_offset + 8.0),
    );
    let y = ctx.canvas_top + TOP_PAD + rel_line as f32 * ctx.cell_h;
    const PROMPT_H: f32 = 64.0;
    let max_bottom = (ctx.win_h - STATUS_BAR_H - 6.0).max(ctx.canvas_top + PROMPT_H);
    let y = (y + ctx.cell_h + 6.0).clamp(
        ctx.canvas_top + TOP_PAD,
        (max_bottom - PROMPT_H).max(ctx.canvas_top + TOP_PAD),
    );
    Some(
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(220.0))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_1()
            .border_color(gpui::rgb(theme.accent))
            .rounded_none()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .px(px(8.0))
            .py(px(4.0))
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("Rename"),
            )
            .child(
                div()
                    .h(px(20.0))
                    .overflow_hidden()
                    .bg(Background::from(gpui::rgb(theme.bg_editor)))
                    .border_1()
                    .border_color(gpui::rgb(theme.accent))
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .px(px(6.0))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(rename.input.clone()),
                    )
                    .child(
                        div()
                            .w(px(2.0))
                            .h(px(13.0))
                            .flex_shrink_0()
                            .rounded_none()
                            .bg(Background::from(gpui::rgb(theme.accent))),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("Enter to confirm · Esc to cancel"),
            ),
    )
}
