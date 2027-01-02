//! Per-row rendering for the LSP completion popup.
//!
//! Extracted from `view_lsp_overlays.rs` to keep that file under the LOC cap.

use crate::fuzzy_highlight::{SpanKind, fuzzy_match_indices, split_spans};
use crate::theme::Theme;
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px, transparent_black};
use meow_engine::completion_state::EngineCompletionItem;

/// Render a single completion popup row for `item`.
///
/// `is_sel` marks the active row; `prefix` is the matched prefix used to
/// highlight matched characters in the label.
pub(crate) fn render_completion_row(
    item: &EngineCompletionItem,
    is_sel: bool,
    prefix: &str,
    theme: &Theme,
) -> Div {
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
    row
}

/// Render a completion label with the matched prefix highlighted.
///
/// The matched characters (case-insensitive subsequence of `prefix`) are
/// painted in `theme.accent` with a bold weight; unmatched characters use the
/// default `ink`. UTF-8-safe via `crate::fuzzy_highlight`.
pub(crate) fn render_completion_label(
    label: &str,
    prefix: &str,
    theme: &Theme,
    ink: gpui::Rgba,
) -> Div {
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
