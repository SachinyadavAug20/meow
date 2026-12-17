//! Unified modal shell — one consistent floating modal chrome shared by all
//! modals (Fuzzy Finder, Live Grep, Theme Picker, Command Palette).
//!
//! Replaces the four hand-rolled modal layouts with a single system:
//! dimmed scrim backdrop, crisp elevated card, uniform search header,
//! uniform list rows, and a compact footer bar. All measurements come from
//! [`crate::tokens`].

use gpui::prelude::FluentBuilder;
use gpui::{Background, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px};
use meow_core::Mode;

use crate::overlays::modal_backdrop;
use crate::theme::Theme;
use crate::tokens::{
    MODAL_FOOTER_H, MODAL_MAX_H, MODAL_MAX_W_SINGLE, MODAL_MAX_W_SPLIT, MODAL_ROW_H, RADIUS_LG,
    RADIUS_MD, SPACE_LG, SPACE_MD,
};

/// Build the outer dimmed backdrop that centers a modal card over the whole
/// window. Clicking the scrim (not the card) closes the modal.
pub fn modal_shell<F>(
    cx: &mut gpui::Context<crate::view::EditorView>,
    card: Div,
    on_backdrop: F,
) -> Div
where
    F: Fn(&mut crate::view::EditorView, &mut gpui::Context<crate::view::EditorView>) + 'static,
{
    modal_backdrop(cx, card, on_backdrop)
}

/// Base modal card styling. `is_split` chooses split-pane vs single-pane max
/// width. Caller adds header / list / footer children.
pub fn modal_card(theme: &Theme, is_split: bool) -> Div {
    let max_w = if is_split {
        gpui::relative(0.90)
    } else {
        gpui::relative(0.85)
    };
    div()
        .w(if is_split {
            px(MODAL_MAX_W_SPLIT)
        } else {
            px(MODAL_MAX_W_SINGLE)
        })
        .max_w(max_w)
        .h(px(460.0))
        .max_h(px(MODAL_MAX_H))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(RADIUS_LG))
        .flex()
        .flex_col()
}

/// Uniform search / command header: leading icon, query text (with visible
/// accent caret or muted placeholder), right-aligned muted result-count badge.
/// Fixed height `MODAL_ROW_H` with a bottom hairline `border_subtle`.
pub fn search_header(theme: &Theme, leading: Div, query: Div, badge: Option<Div>) -> Div {
    let mut el = div()
        .h(px(MODAL_ROW_H))
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(leading)
        .child(query);
    if let Some(badge) = badge {
        el = el.child(badge);
    }
    el
}

/// Leading search/command icon (magnifying glass / chevron / prompt glyph).
pub fn search_icon_div(theme: &Theme, glyph: &str) -> Div {
    div()
        .text_color(gpui::rgb(theme.mode_command))
        .font_weight(FontWeight::BOLD)
        .text_size(px(13.0))
        .child(glyph.to_string())
}

/// Query text input display: shows the typed query with an accent caret, or a
/// muted placeholder when empty.
pub fn query_text_div(theme: &Theme, query: &str, placeholder: &str) -> Div {
    let has_text = !query.is_empty();
    let text = if has_text {
        format!("{} |", query)
    } else {
        placeholder.to_string()
    };
    div()
        .text_color(if has_text {
            gpui::rgb(theme.foreground)
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .flex_1()
        .text_size(px(13.0))
        .child(text)
}

/// Right-aligned result-count badge (e.g. "47 files"). `text_color` lets a
/// selected row render the count in `fg_primary` instead of dim `fg_muted`.
pub fn result_count_badge(count: usize, label: &str, text_color: u32) -> Div {
    div()
        .text_size(px(11.0))
        .text_color(gpui::rgb(text_color))
        .child(format!("{count} {label}"))
}

/// List container for modal rows: fills remaining height, vertical scroll,
/// clips rows so the footer is never overlapped.
pub fn modal_list<I>(children: I) -> Div
where
    I: IntoIterator,
    I::Item: gpui::IntoElement,
{
    div()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .children(children)
}

/// A single modal row. `is_sel` applies the selected surface + left accent bar;
/// hover is applied by the caller via `.hover(...)`.
///
/// The selected row is painted solid Mint (#A6F0C6) with rounded corners and a
/// horizontal margin so it reads as a lifted pill; typography and icons invert
/// to dark (#10131B) for high contrast on dark themes.
pub fn modal_row(theme: &Theme, is_sel: bool) -> Div {
    let mut el = div()
        .h(px(MODAL_ROW_H))
        .when(is_sel, |this| this.mx(px(6.0)))
        .px(px(SPACE_LG))
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .cursor_pointer()
        .text_size(px(13.0))
        .rounded(if is_sel {
            gpui::px(7.0)
        } else {
            gpui::px(RADIUS_MD)
        })
        .text_color(if is_sel {
            gpui::rgb(0x10131B)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_sel {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        });
    if !is_sel {
        el = el.hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    }
    el
}

/// Right-aligned monospace shortcut keycap badge (e.g. "Ctrl+P").
pub fn keycap_badge(theme: &Theme, text: &str) -> Div {
    div()
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .font_weight(FontWeight::BOLD)
        .child(text.to_string())
}

/// Uniform footer bar: top hairline `border_subtle`, `bg(theme.bg_panel)`,
/// compact keycap hints. Fixed height `MODAL_FOOTER_H`.
pub fn modal_footer(theme: &Theme, hints: Div) -> Div {
    div()
        .h(px(MODAL_FOOTER_H))
        .flex()
        .items_center()
        .gap(px(14.0))
        .px(px(14.0))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(hints)
}

/// Build the standard keycap hint string: `↑↓ navigate · ↵ select · Esc close`.
pub fn default_hints() -> Div {
    div().child("↑↓ navigate  •  ↵ select  •  Esc close")
}

/// Close the modal: return to Normal mode.
pub fn close_modal(
    view: &mut crate::view::EditorView,
    cx: &mut gpui::Context<crate::view::EditorView>,
) {
    view.session.vim.mode = Mode::Normal;
    cx.notify();
}
