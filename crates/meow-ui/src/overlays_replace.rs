//! Find & Replace overlay bar (Ctrl+H). Sharp `0px` grid: `rounded_none`,
//! `theme.fg_primary` on inputs, `theme.accent_fg()` on primary buttons.
//!
//! Anchored at the **top-right of the editor canvas** (just below the
//! breadcrumb bar) so the Status Bar stays 100% unobstructed.

use crate::minimap_layout::MINIMAP_WIDTH;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{Background, Div, FontWeight, ParentElement, SharedString, Styled, div, px};

/// Top offset of the Find & Replace bar: below Tab Bar + Breadcrumb + 8px gap.
const FIND_REPLACE_TOP: f32 = TAB_BAR_H + BREADCRUMB_H + 8.0;
/// Right offset: leaves room for the minimap + 16px gap.
const FIND_REPLACE_RIGHT: f32 = MINIMAP_WIDTH + 16.0;
/// Fixed width of the bar.
const FIND_REPLACE_W: f32 = 460.0;

/// Render the Find & Replace bar. Returns an empty `div()` when closed.
pub fn render_find_replace_bar(view: &EditorView, theme: &Theme) -> Div {
    if !view.find_replace_open {
        return div();
    }

    let state = &view.find_replace;
    let active = state.active_index.unwrap_or(0);
    let total = state.matches.len();
    let match_info = if total > 0 {
        format!("{} / {}", active + 1, total)
    } else {
        "0 / 0".to_string()
    };

    // Outer container: top-right of canvas, never covers the Status Bar.
    let mut bar = div()
        .absolute()
        .top(px(FIND_REPLACE_TOP))
        .right(px(FIND_REPLACE_RIGHT))
        .w(px(FIND_REPLACE_W))
        .border_t_2()
        .border_color(gpui::rgb(theme.accent))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_SM));

    // --- Row 1: Find ------------------------------------------------------
    bar = bar.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_XS))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .whitespace_nowrap()
                    .child("Find"),
            )
            .child(
                // Find input: flexes to fill, min width 160px.
                div()
                    .flex_1()
                    .min_w_0()
                    .min_w(px(160.0))
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_SM))
                    .py(px(SPACE_XS))
                    .bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .rounded_none()
                    .text_size(px(13.0))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .whitespace_nowrap()
                    .child(state.query.clone()),
            )
            .child(toggle_chip(theme, "Aa", state.case_sensitive))
            .child(toggle_chip(theme, ".*", state.use_regex))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .whitespace_nowrap()
                    .child(SharedString::from(match_info)),
            )
            .child(div().flex_1())
            .child(action_key("↑", theme, false))
            .child(action_key("↓", theme, false))
            .child(keycap("Esc", theme)),
    );

    // --- Row 2: Replace ---------------------------------------------------
    bar = bar.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_XS))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .whitespace_nowrap()
                    .child("Replace"),
            )
            .child(
                // Replace input: flexes to fill, min width 160px.
                div()
                    .flex_1()
                    .min_w_0()
                    .min_w(px(160.0))
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .px(px(SPACE_SM))
                    .py(px(SPACE_XS))
                    .bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .rounded_none()
                    .text_size(px(13.0))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .whitespace_nowrap()
                    .child(state.replacement.clone()),
            )
            .child(div().flex_1())
            .child(secondary_button("Replace", theme))
            .child(primary_button("All", theme)),
    );

    bar
}

/// Case / regex toggle chip.
fn toggle_chip(theme: &Theme, label: &str, active: bool) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(24.0))
        .h(px(24.0))
        .bg(if active {
            Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(11.0))
        .text_color(if active {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.fg_primary)
        })
        .cursor_pointer()
        .child(label)
}

/// Prev / Next navigation key.
fn action_key(label: &str, theme: &Theme, _primary: bool) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(24.0))
        .h(px(24.0))
        .bg(Background::from(gpui::rgb(theme.bg_hover)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child(label)
}

/// `[Esc]` bordered keycap.
fn keycap(label: &str, theme: &Theme) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(32.0))
        .h(px(24.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .font_family(theme.code_font.clone())
        .child(label)
}

/// Secondary action button: `bg(theme.bg_elevated)`, `1px border_strong`,
/// `fg_primary` text, `px(8)`, `whitespace_nowrap`.
fn secondary_button(label: &str, theme: &Theme) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(8.0))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .child(label)
}

/// Primary CTA button: `bg(theme.accent)`, `accent_fg()` text, `px(10)`,
/// `whitespace_nowrap`.
fn primary_button(label: &str, theme: &Theme) -> Div {
    let label = SharedString::from(label.to_string());
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(10.0))
        .py(px(6.0))
        .bg(Background::from(gpui::rgb(theme.accent)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.accent_fg()))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::{FIND_REPLACE_RIGHT, FIND_REPLACE_TOP, FIND_REPLACE_W};
    use meow_engine::find_replace::FindReplaceState;

    #[test]
    fn match_info_formats() {
        let _state = FindReplaceState::new();
        assert_eq!(_state.match_count(), 0);
        assert!(!_state.has_active());
    }

    #[test]
    fn layout_constants_are_sane() {
        const { assert!(FIND_REPLACE_TOP > 0.0) };
        const { assert!(FIND_REPLACE_RIGHT > 0.0) };
        const { assert!(FIND_REPLACE_W > 0.0) };
    }
}
