//! LSP intelliSense overlay renderers (completion popup, signature help bar,
//! rename prompt).
//!
//! Purely visual — no interaction handlers — so QA screenshots can
//! pixel-inspect anchoring, padding, and contrast with zero external server.
//! Kept in its own module so `view_render_overlays.rs stays under the 300 LOC
//! cap.

use crate::canvas_painting::{LEFT_PAD, TOP_PAD};
use crate::theme::Theme;
use crate::view::EditorView;
use crate::view_lsp_signature::render_signature_help;
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px, transparent_black};

/// Layout context shared by the LSP intelliSense overlay renderers so each
/// helper stays under the clippy argument limit.
#[derive(Clone, Copy)]
pub(crate) struct LayoutCtx {
    pub(crate) cell_w: f32,
    pub(crate) cell_h: f32,
    pub(crate) gutter_w: f32,
    pub(crate) canvas_top: f32,
    pub(crate) win_w: f32,
    pub(crate) win_h: f32,
}

/// Render LSP intelliSense overlays when their engine state is present.
///
/// The layer is `.absolute().inset_0().size_full()` so every child that uses
/// `.absolute().left().top()` positions itself relative to the full window
/// (not a collapsed in-flow div), guaranteeing popups paint above the editor
/// canvas even on frame 1 when cell metrics are still default values.
pub(crate) fn render_lsp_overlays(view: &EditorView, theme: &Theme, ctx: LayoutCtx) -> Div {
    let mut layer = div().absolute().inset_0().size_full();
    if let Some(card) = render_completion_popup(view, theme, &ctx) {
        layer = layer.child(card);
    }
    let (sig_x, sig_y) = cursor_anchor(view, &ctx);
    if !view.session.completion_state.rename.visible
        && let Some(bar) = render_signature_help(
            view,
            theme,
            sig_x,
            sig_y,
            ctx.win_w,
            ctx.win_h,
            ctx.canvas_top,
            ctx.gutter_w,
        )
    {
        layer = layer.child(bar);
    }
    if let Some(prompt) = render_rename_prompt(view, theme, &ctx) {
        layer = layer.child(prompt);
    }
    layer
}

/// Cursor screen anchor (top-left of the cell under the cursor).
///
/// Guards against frame-1 zero cell metrics (cell_w/cell_h/canvas_top may be
/// default values on the very first paint before `measure_cell_metrics` has
/// run). Falls back to sensible defaults so popups never collapse or render
/// off-screen on frame 1.
fn cursor_anchor(view: &EditorView, ctx: &LayoutCtx) -> (f32, f32) {
    let buf = view.get_buffer();
    let pos = buf.map(|b| b.cursor_position()).unwrap_or_default();
    // Frame-1 guard: if cell metrics are still zero/unmeasured, use defaults.
    let cell_w = if ctx.cell_w > 0.0 { ctx.cell_w } else { 8.4 };
    let cell_h = if ctx.cell_h > 0.0 { ctx.cell_h } else { 22.0 };
    let canvas_top = if ctx.canvas_top > 0.0 {
        ctx.canvas_top
    } else {
        44.0
    };
    let scroll_top = view.session.workspace.scroll_top;
    let rel_line = pos.line.saturating_sub(scroll_top);
    let x = crate::tokens::RAIL_W + ctx.gutter_w + LEFT_PAD + pos.col as f32 * cell_w;
    let y = canvas_top + TOP_PAD + rel_line as f32 * cell_h;
    (x, y)
}

/// IntelliSense autocomplete popup: 8 items with kind badges, labels,
/// right-aligned details, active-row highlight, and a 1-line doc footer.
fn render_completion_popup(view: &EditorView, theme: &Theme, ctx: &LayoutCtx) -> Option<Div> {
    let comp = &view.session.completion_state.completion;
    if !comp.is_open() {
        return None;
    }
    let (x, y) = cursor_anchor(view, ctx);
    let cell_h = if ctx.cell_h > 0.0 { ctx.cell_h } else { 22.0 };
    let canvas_top = if ctx.canvas_top > 0.0 {
        ctx.canvas_top
    } else {
        44.0
    };
    let w = 340.0_f32.min((ctx.win_w - crate::tokens::RAIL_W - 16.0).max(200.0));
    let mut x = x;
    let mut y = y + cell_h; // below the cursor line
    let min_x = crate::tokens::RAIL_W + ctx.gutter_w;
    if x + w > ctx.win_w - 12.0 {
        x = (ctx.win_w - w - 12.0).max(min_x);
    }
    x = x.max(crate::tokens::RAIL_W + 8.0);
    let rows_h = comp.filtered.len().min(8) as f32 * 26.0;
    let has_doc = comp
        .filtered
        .get(comp.selected)
        .copied()
        .and_then(|idx| comp.items.get(idx))
        .and_then(|i| i.documentation.as_deref())
        .is_some_and(|d| !d.is_empty());
    let total_h = rows_h + if has_doc { 24.0 } else { 2.0 };
    let max_bottom = (ctx.win_h - crate::tokens::STATUS_BAR_H - 6.0).max(canvas_top + total_h);
    if y + total_h > max_bottom && y - cell_h - total_h >= canvas_top {
        y = y - cell_h - total_h;
    }
    y = y.clamp(canvas_top, (max_bottom - total_h).max(canvas_top));

    let mut card = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(340.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col();

    let selected = comp.selected;
    for (i, &idx) in comp.filtered.iter().enumerate().take(8) {
        let item = &comp.items[idx];
        let is_sel = i == selected;
        let mut row = div()
            .h(px(26.0))
            .flex()
            .items_center()
            .px(px(8.0))
            .rounded_none()
            .text_size(px(12.0))
            .bg(if is_sel {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(transparent_black())
            })
            .text_color(if is_sel {
                gpui::rgb(theme.accent_fg())
            } else {
                gpui::rgb(theme.fg_secondary)
            });
        let ink = if is_sel {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        };
        row = row.child(
            div()
                .w(px(24.0))
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if is_sel {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.accent)
                })
                .child(item.kind.badge_label().to_string()),
        );
        row = row.child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .text_color(ink)
                .child(item.label.clone()),
        );
        if let Some(detail) = &item.detail {
            row = row.child(
                div()
                    .text_size(px(10.0))
                    .text_color(if is_sel {
                        gpui::rgb(theme.accent_fg())
                    } else {
                        gpui::rgb(theme.fg_muted)
                    })
                    .child(detail.clone()),
            );
        }
        card = card.child(row);
    }
    // 1-line doc footer for the selected item.
    let doc = comp
        .filtered
        .get(selected)
        .copied()
        .and_then(|idx| comp.items.get(idx))
        .and_then(|i| i.documentation.clone())
        .unwrap_or_default();
    if !doc.is_empty() {
        card = card.child(
            div()
                .h(px(22.0))
                .px(px(8.0))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(doc),
        );
    }
    Some(card)
}

/// Sharp `0px` `grn` Rename prompt pre-filled with the identifier under the
/// cursor.
///
/// Anchored **below** the cursor line (`cursor_y + cell_h + 6.0`), clamped
/// inside canvas bounds so it never overlaps the Signature Help bar above.
fn render_rename_prompt(view: &EditorView, theme: &Theme, ctx: &LayoutCtx) -> Option<Div> {
    let rename = &view.session.completion_state.rename;
    if !rename.visible {
        return None;
    }
    let scroll_top = view.session.workspace.scroll_top;
    let rel_line = rename.line.saturating_sub(scroll_top);
    let raw_x = crate::tokens::RAIL_W + ctx.gutter_w + LEFT_PAD + rename.col as f32 * ctx.cell_w;
    let x = raw_x.clamp(
        crate::tokens::RAIL_W + 8.0,
        (ctx.win_w - 232.0).max(crate::tokens::RAIL_W + 8.0),
    );
    let y = ctx.canvas_top + TOP_PAD + rel_line as f32 * ctx.cell_h;
    const PROMPT_H: f32 = 64.0;
    let max_bottom = (ctx.win_h - crate::tokens::STATUS_BAR_H - 6.0).max(ctx.canvas_top + PROMPT_H);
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
