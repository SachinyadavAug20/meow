//! LSP intelliSense overlay renderers (completion popup, signature help bar,
//! rename prompt).
//!
//! Purely visual — no interaction handlers — so QA screenshots can
//! pixel-inspect anchoring, padding, and contrast with zero external server.
//! Kept in its own module so `view_render_overlays.rs stays under the 300 LOC
//! cap.
use crate::fuzzy_highlight::{
    ClampConfig, SpanKind, clamp_popup, fuzzy_match_indices, split_spans,
};
use crate::overlays::overlays_hover::editor_left_offset;
use crate::theme::Theme;
use crate::view::EditorView;
use crate::view::view_lsp_signature::{cursor_anchor, render_rename_prompt, render_signature_help};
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
            editor_left_offset(view),
        )
    {
        layer = layer.child(bar);
    }
    if let Some(prompt) = render_rename_prompt(view, theme, ctx) {
        layer = layer.child(prompt);
    }
    layer
}
/// IntelliSense autocomplete popup: kind badges, matched-prefix highlight,
/// right-aligned detail, active-row highlight, and a 1-line doc footer.
fn render_completion_popup(view: &EditorView, theme: &Theme, ctx: &LayoutCtx) -> Option<Div> {
    let comp = &view.session.completion_state.completion;
    if !comp.is_open() {
        return None;
    }
    let left_offset = editor_left_offset(view);
    let (x, y) = cursor_anchor(view, ctx);
    let cell_h = if ctx.cell_h > 0.0 { ctx.cell_h } else { 22.0 };
    let canvas_top = if ctx.canvas_top > 0.0 {
        ctx.canvas_top
    } else {
        44.0
    };
    let w = 340.0_f32.min((ctx.win_w - left_offset - 16.0).max(200.0));
    let min_x = left_offset + ctx.gutter_w;
    let selected = comp.selected;
    let rows_h = comp.filtered.len().min(8) as f32 * 26.0;
    let has_doc = comp
        .filtered
        .get(comp.selected)
        .copied()
        .and_then(|idx| comp.items.get(idx))
        .and_then(|i| i.documentation.as_deref())
        .is_some_and(|d| !d.is_empty());
    let total_h = rows_h + if has_doc { 24.0 } else { 2.0 };
    // Pure viewport clamp: never overflow right or bottom edges.
    let below = y + cell_h;
    let (x, y) = clamp_popup(ClampConfig {
        x,
        y: below,
        w,
        h: total_h,
        win_w: ctx.win_w,
        win_h: ctx.win_h,
        min_x,
        min_y: canvas_top,
        anchor_below_height: cell_h,
    });
    let x = x.max(left_offset + 8.0);
    let mut card = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col();
    let prefix = &comp.prefix;
    for (i, &idx) in comp.filtered.iter().enumerate().take(8) {
        let item = &comp.items[idx];
        let is_sel = i == selected;
        let ink = if is_sel {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        };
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
            });
        row = row.child(div().w(px(2.0)).flex_shrink_0().bg(if is_sel {
            Background::from(gpui::rgb(theme.accent_fg()))
        } else {
            Background::from(transparent_black())
        }));
        // Kind badge.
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
        // Label with matched-prefix highlight, flex_1 so it ellipsizes.
        row = row.child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .flex_row()
                .items_center()
                .child(render_completion_label(&item.label, prefix, theme, ink)),
        );
        // Right-aligned type/detail.
        if let Some(detail) = &item.detail {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .text_size(px(10.0))
                    .text_color(if is_sel {
                        gpui::rgb(theme.accent_fg())
                    } else {
                        gpui::rgb(theme.fg_secondary)
                    })
                    .child(detail.clone()),
            );
        }
        card = card.child(row);
    }
    // 1-line doc footer for the selected item.
    let doc = comp
        .filtered
        .get(comp.selected)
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
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(doc),
        );
    }
    Some(card)
}

/// Render a completion label with the matched prefix highlighted.
///
/// The matched characters (case-insensitive subsequence of `prefix`) are
/// painted in `theme.accent` with a bold weight; unmatched characters use the
/// default `ink`. UTF-8-safe via `crate::fuzzy_highlight`.
fn render_completion_label(label: &str, prefix: &str, theme: &Theme, ink: gpui::Rgba) -> Div {
    let mut row = div().flex().flex_row().items_center();
    if prefix.is_empty() {
        row = row.child(div().text_color(ink).child(label.to_string()));
        return row;
    }
    if let Some(indices) = fuzzy_match_indices(prefix, label) {
        for span in split_spans(label, &indices) {
            let text = &label[span.start..span.end];
            let mut tdiv = div().text_color(if span.kind == SpanKind::Matched {
                gpui::rgb(theme.accent)
            } else {
                ink
            });
            if span.kind == SpanKind::Matched {
                tdiv = tdiv.font_weight(FontWeight::BOLD);
            }
            row = row.child(tdiv.child(text.to_string()));
        }
    } else {
        row = row.child(div().text_color(ink).child(label.to_string()));
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_popup_below_anchor_when_room() {
        let (_x, y) = clamp_popup(ClampConfig {
            x: 100.0,
            y: 100.0,
            w: 200.0,
            h: 100.0,
            win_w: 800.0,
            win_h: 600.0,
            min_x: 0.0,
            min_y: 0.0,
            anchor_below_height: 22.0,
        });
        assert_eq!(y, 100.0);
    }

    #[test]
    fn clamp_popup_clamp_right_edge() {
        let (x, _y) = clamp_popup(ClampConfig {
            x: 700.0,
            y: 100.0,
            w: 200.0,
            h: 100.0,
            win_w: 800.0,
            win_h: 600.0,
            min_x: 0.0,
            min_y: 0.0,
            anchor_below_height: 22.0,
        });
        assert_eq!(x, 600.0);
    }

    #[test]
    fn clamp_popup_clamps_bottom_edge() {
        let (x, y) = clamp_popup(ClampConfig {
            x: 100.0,
            y: 580.0,
            w: 200.0,
            h: 100.0,
            win_w: 800.0,
            win_h: 600.0,
            min_x: 0.0,
            min_y: 0.0,
            anchor_below_height: 22.0,
        });
        assert_eq!(x, 100.0);
        assert_eq!(y, 458.0);
    }

    #[test]
    fn clamp_popup_zero_size_viewport_guard() {
        let (x, y) = clamp_popup(ClampConfig {
            x: 50.0,
            y: 50.0,
            w: 100.0,
            h: 100.0,
            win_w: 0.0,
            win_h: 0.0,
            min_x: 0.0,
            min_y: 0.0,
            anchor_below_height: 22.0,
        });
        assert_eq!((x, y), (0.0, 0.0));
    }
}
