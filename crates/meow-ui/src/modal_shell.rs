//! Unified modal shell — one consistent floating modal chrome shared by all
//! modals (Fuzzy Finder, Live Grep, Theme Picker, Command Palette).
//!
//! Replaces the four hand-rolled modal layouts with a single system:
//! dimmed scrim backdrop, crisp elevated card, uniform search header,
//! uniform list rows, and a compact footer bar. All measurements come from
//! [`crate::tokens`].

use gpui::prelude::FluentBuilder;
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::Mode;

use crate::overlays::modal_backdrop;
use crate::theme::Theme;
use crate::tokens::{
    KEYCAP_FONT, KEYCAP_H, KEYCAP_PAD_X, MODAL_FOOTER_H, MODAL_HEADER_H, MODAL_MAX_H,
    MODAL_MAX_W_SINGLE, MODAL_MAX_W_SPLIT, MODAL_ROW_H, SPACE_LG, SPACE_MD, TEXT_CHROME,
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
/// width. `viewport_w`/`viewport_h` are the live window dimensions used to
/// clamp the card so it never clips off-screen on small windows
/// (`640×480` to quarter/half tiles). Caller adds header / list / footer
/// children.
pub fn modal_card(theme: &Theme, is_split: bool, viewport_w: f32, viewport_h: f32) -> Div {
    let (ideal_w, ideal_h) = if is_split {
        (MODAL_MAX_W_SPLIT, MODAL_MAX_H)
    } else {
        (MODAL_MAX_W_SINGLE, MODAL_MAX_H)
    };
    let (w, h) =
        crate::responsive::clamp_modal_size(viewport_w, viewport_h, ideal_w, ideal_h, 16.0);
    let max_w = gpui::relative(0.85);
    div()
        .w(px(w))
        .max_w(max_w)
        .max_h(px(h))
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

/// Leading header glyph: a 14px Lucide icon tinted `theme.accent`, wrapped in
/// a centered 14×14 box so all modal headers share one icon language.
pub fn leading_icon(icon: impl gpui::IntoElement) -> Div {
    div()
        .w(px(14.0))
        .h(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon)
}

/// Query text input display: shows the typed query with a flush geometric
/// caret, or a muted placeholder when empty.
pub fn query_text_div(theme: &Theme, query: &str, placeholder: &str) -> Div {
    let has_text = !query.is_empty();
    let make_caret = || {
        div()
            .w(px(2.0))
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
                .child(div().ml(px(2.0)).flex_shrink_0().child(make_caret()))
        })
        .when(!has_text, |this| {
            this.child(make_caret()).child(
                div()
                    .ml(px(2.0))
                    .whitespace_nowrap()
                    .child(placeholder.to_string()),
            )
        })
}

/// Right-aligned result-count badge (e.g. "47 files"). `text_color` lets a
/// selected row render the count in `fg_primary` instead of dim `fg_muted`.
pub fn result_count_badge(count: usize, label: &str, text_color: u32) -> Div {
    div()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(text_color))
        .child(format!("{count} {label}"))
}

/// Format a picker counter safely (`"0 symbols"` when empty, `"1 / 14 symbols"`
/// otherwise), avoiding `"1 / 0 symbols"` off-by-one strings.
pub fn format_picker_count(selected: usize, total: usize, noun: &str) -> String {
    if total == 0 {
        format!("0 {noun}")
    } else {
        let pos = selected.min(total - 1) + 1;
        format!("{pos} / {total} {noun}")
    }
}

/// Safe picker count badge using [`format_picker_count`].
pub fn picker_count_badge(selected: usize, total: usize, noun: &str, text_color: u32) -> Div {
    div()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(text_color))
        .child(format_picker_count(selected, total, noun))
}

/// List container for modal rows: fills remaining height, vertical scroll,
/// clips rows so the footer is never overlapped. Uniform inner inset padding.
/// Extra bottom padding so the last visible row never kisses the footer.
/// Fixed height (`12 * MODAL_ROW_H = 360px`) locks the scrollable list to an
/// exact integer multiple of row height so the bottom row is never sliced
/// horizontally by the footer.
pub fn modal_list<I>(children: I) -> Div
where
    I: IntoIterator,
    I::Item: gpui::IntoElement,
{
    div()
        .w_full()
        .h(px(12.0 * MODAL_ROW_H))
        .min_h_0()
        .flex()
        .flex_col()
        .px(px(6.0))
        .py(px(6.0))
        .pb(px(4.0))
        .gap(px(2.0))
        .children(children)
}

/// Right-aligned monospace shortcut keycap badge (e.g. "Ctrl+P").
pub fn keycap_badge(theme: &Theme, text: &str) -> Div {
    div()
        .text_size(px(KEYCAP_FONT))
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
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(hints)
}

/// A single keycap hint pair: a crisp mini keycap + action label.
///
/// Used by [`render_modal_footer`] for consistent, concise hints across all
/// four modals. Keycap uses `KEYCAP_H` (18px), `KEYCAP_PAD_X`, `KEYCAP_FONT`,
/// `border_1()`, `bg(theme.bg_editor)`, `.rounded_none()`.
fn modal_hint_pair(theme: &Theme, key: &str, action: &str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .w(px(KEYCAP_H))
                .h(px(KEYCAP_H))
                .flex()
                .items_center()
                .justify_center()
                .px(px(KEYCAP_PAD_X))
                .py(px(1.0))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .rounded_none()
                .text_size(px(KEYCAP_FONT))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(key.to_string()),
        )
        .child(
            div()
                .text_size(px(TEXT_CHROME))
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

#[cfg(test)]
mod tests {
    use super::format_picker_count;

    #[test]
    fn picker_count_handles_zero_and_clamps_selection() {
        assert_eq!(format_picker_count(0, 0, "symbols"), "0 symbols");
        assert_eq!(format_picker_count(3, 0, "matches"), "0 matches");
        assert_eq!(format_picker_count(0, 5, "symbols"), "1 / 5 symbols");
        assert_eq!(format_picker_count(99, 5, "symbols"), "5 / 5 symbols");
    }
}
