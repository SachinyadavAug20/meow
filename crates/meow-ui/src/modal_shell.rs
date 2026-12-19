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
    MODAL_FOOTER_H, MODAL_HEADER_H, MODAL_MAX_H, MODAL_MAX_W_SINGLE, MODAL_MAX_W_SPLIT,
    MODAL_ROW_H, SPACE_LG, SPACE_MD,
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
        .rounded_none()
        .flex()
        .flex_col()
}

/// Uniform search / command header: leading icon, query text (with visible
/// accent caret or muted placeholder), right-aligned muted result-count badge.
/// Fixed height `MODAL_HEADER_H` with a bottom hairline `border_subtle`.
pub fn search_header(theme: &Theme, leading: Div, query: Div, badge: Option<Div>) -> Div {
    let mut el = div()
        .h(px(MODAL_HEADER_H))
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

/// Leading header glyph: a 14px Lucide icon tinted `theme.accent`.
///
/// Every modal header uses this — a real icon, never a bare text glyph — so
/// Fuzzy Finder, Live Grep, Theme Picker and Command Palette share one
/// header language.
pub fn leading_icon(icon: impl gpui::IntoElement) -> Div {
    div().flex_shrink_0().child(icon)
}

/// Query text input display: shows the typed query with a flush geometric
/// caret, or a muted placeholder when empty.
///
/// The caret is a 1.5px × 15px accent-colored rectangle placed flush (1px
/// gap) after the last character — no fake pipe cursor that floats the cursor
/// far from the text.
pub fn query_text_div(theme: &Theme, query: &str, placeholder: &str) -> Div {
    let has_text = !query.is_empty();
    let make_caret = || {
        div()
            .w(px(1.5))
            .h(px(15.0))
            .flex_shrink_0()
            .rounded_none()
            .bg(Background::from(gpui::rgb(theme.accent)))
    };
    div()
        .text_color(if has_text {
            gpui::rgb(theme.foreground)
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .flex()
        .flex_row()
        .items_center()
        .text_size(px(13.0))
        .when(has_text, |this| {
            this.child(div().whitespace_nowrap().child(query.to_string()))
                .child(div().ml(px(1.0)).flex_shrink_0().child(make_caret()))
        })
        .when(!has_text, |this| {
            this.child(make_caret()).child(
                div()
                    .ml(px(3.0))
                    .whitespace_nowrap()
                    .child(placeholder.to_string()),
            )
        })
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
/// clips rows so the footer is never overlapped. Uniform inner inset padding.
pub fn modal_list<I>(children: I) -> Div
where
    I: IntoIterator,
    I::Item: gpui::IntoElement,
{
    div()
        .w_full()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(6.0))
        .py(px(6.0))
        .gap(px(2.0))
        .children(children)
}

/// A single modal row. `is_sel` applies the selected surface + left accent bar;
/// hover is applied by the caller via `.hover(...)`.
///
/// Every row (selected, hovered, idle) shares identical outer geometry so
/// hover never shifts content. Idle rows use `transparent_black()` (no rounded
/// corners fighting the card surface), eliminating triangular corner-notch
/// artifacts. Selected rows use a solid `theme.accent` pill with
/// [`Theme::accent_fg`] ink, so the same selection reads correctly on bright
/// accents (Meow Mint) and deep accents (GitHub Light blue) alike.
pub fn modal_row(theme: &Theme, is_sel: bool) -> Div {
    let ink = theme.accent_fg();
    let mut el = div()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        // `.flex_shrink_0() + .min_h()` is mandatory: without it GPUI flexbox
        // compresses rows inside a scrollable modal_list to ~8px, crushing all
        // 43 command rows into an overlapping unreadable stack.
        .flex_shrink_0()
        .h(px(MODAL_ROW_H))
        .min_h(px(MODAL_ROW_H))
        .px(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_MD))
        .cursor_pointer()
        .text_size(px(13.0))
        .rounded_none()
        .text_color(if is_sel {
            gpui::rgb(ink)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_sel {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::transparent_black())
        });
    if is_sel {
        el = el.border_l(px(2.0)).border_color(gpui::rgb(theme.accent));
    } else {
        el = el.border_l(px(2.0)).border_color(gpui::transparent_black());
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

/// A single keycap hint pair: a crisp mini keycap + action label.
///
/// Used by [`render_modal_footer`] for consistent, concise hints across all
/// four modals.
fn modal_hint_pair(theme: &Theme, key: &str, action: &str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .px(px(4.0))
                .py(px(1.0))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(key.to_string()),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(action.to_string()),
        )
}

/// Render a unified modal footer bar from `(key, action)` hint pairs.
///
/// Fixed height `MODAL_FOOTER_H` (28px), `bg(theme.bg_panel)`, top hairline
/// `border_subtle`, `px(12.0)`, `flex().items_center().gap(px(12.0))`.
/// Each hint pair renders a mini keycap followed by the action label.
pub fn render_modal_footer(hints: &[(&str, &str)], theme: &Theme) -> Div {
    let mut bar = div()
        .h(px(MODAL_FOOTER_H))
        .px(px(12.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .gap(px(12.0));
    for (key, action) in hints {
        bar = bar.child(modal_hint_pair(theme, key, action));
    }
    bar
}

/// Build the standard keycap hint string: `↑↓ navigate · ↵ select · Esc close`.
pub fn default_hints() -> Div {
    div().child("↑↓ navigate  ·  ↵ select  ·  Esc close")
}

/// Close the modal: return to Normal mode.
pub fn close_modal(
    view: &mut crate::view::EditorView,
    cx: &mut gpui::Context<crate::view::EditorView>,
) {
    view.session.vim.mode = Mode::Normal;
    cx.notify();
}
