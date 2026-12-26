//! Signature help overlay for the LSP intelliSense bar.
//! Split out of `view_lsp_overlays.rs` to keep both files under the 300 LOC cap.

use gpui::{Background, Div, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::view::EditorView;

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
    let min_left = (44.0 + gutter_w).min((win_w - 240.0 - right_pad).max(8.0));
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
