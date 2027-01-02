//! Bottom-anchored Command Sheet chrome for the four navigation pickers
//! (Fuzzy Finder, Live Grep, Command Palette, Theme Picker).
//!
//! Unlike centered blocking confirmation dialogs, the sheet floats above the
//! Status Bar so the editor / Home Screen stays crisp and readable behind a
//! light scrim. Zero rows or footers are ever clipped off-screen.

use gpui::{Background, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::tokens::{
    KEYCAP_FONT, KEYCAP_H, KEYCAP_PAD_X, PICKER_FOOTER_H, RAIL_W, SHEET_MAX_H, SHEET_W_SINGLE,
    SHEET_W_SPLIT, SPACE_LG, STATUS_BAR_H, TEXT_CHROME,
};

/// Bottom-anchored Command Sheet card for the four navigation pickers.
///
/// Unlike centered blocking dialogs, the sheet has a fixed width, a 2px
/// top accent stripe, and bounded height so zero rows or footers are ever
/// clipped off-screen. `max_w` keeps it responsive on smaller windows.
pub fn sheet_card(theme: &Theme, is_split: bool, viewport_w: f32, viewport_h: f32) -> Div {
    let (ideal_w, ideal_h, max_w_rel) = if is_split {
        (SHEET_W_SPLIT, SHEET_MAX_H, gpui::relative(0.92))
    } else {
        (SHEET_W_SINGLE, SHEET_MAX_H, gpui::relative(0.88))
    };
    let (w, h) =
        crate::responsive::clamp_modal_size(viewport_w, viewport_h, ideal_w, ideal_h, 16.0);
    div()
        .w(px(w))
        .max_w(max_w_rel)
        .max_h(px(h))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .border_t_2()
        .border_color(gpui::rgb(theme.accent))
        .rounded_none()
        .flex()
        .flex_col()
        .overflow_hidden()
}

/// Upper-center Command Sheet backdrop anchored below the top bar (`pt(88px)`).
///
/// The editor / Home Screen stays crisp and readable behind a subtle dimmed
/// scrim. Clicking the scrim (not the sheet) closes the picker.
pub fn modal_sheet<F>(
    cx: &mut gpui::Context<crate::view::EditorView>,
    card: Div,
    theme: &Theme,
    on_backdrop: F,
) -> Div
where
    F: Fn(&mut crate::view::EditorView, &mut gpui::Context<crate::view::EditorView>) + 'static,
{
    let scrim = if is_dark_theme(theme) { 0.30 } else { 0.14 };
    div()
        .absolute()
        .top(px(0.0)) // full-height scrim behind the sheet
        .left(px(RAIL_W)) // clear the activity rail on the left
        .right(px(0.0)) // run flush to the right window edge
        .bottom(px(STATUS_BAR_H)) // sit strictly above the Status Bar (never overlaps it)
        .bg(Background::from(scrim_rgba(theme, scrim)))
        .flex()
        .flex_row()
        .items_start()
        .justify_center() // centered horizontally in upper-center (VS Code / Zed style)
        .pt(px(88.0))
        .cursor_pointer() // backdrop is clickable: clicking it closes the picker
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                on_backdrop(this, cx);
            }),
        )
        .child(card.on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        }))
}

/// Pinned picker footer: fixed height, top hairline, always-visible keyboard
/// hints with uniform bordered keycaps including `Esc`.
pub fn render_picker_footer(theme: &Theme, hints: &[(&str, &str)]) -> Div {
    div()
        .h(px(PICKER_FOOTER_H))
        .flex_shrink_0()
        .border_t_1()
        .border_color(gpui::rgb(theme.border))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .flex()
        .items_center()
        .gap(px(10.0))
        .px(px(SPACE_LG))
        .children(
            hints
                .iter()
                .map(|(key, action)| picker_keycap_hint(theme, key, action)),
        )
}

/// A single pinned footer keycap hint pair: bordered mini keycap + action label.
///
/// All keys (`↑↓`, `↵`, `Esc`) render the exact same
/// `.border_1().border_color(theme.border_strong).bg(theme.bg_elevated)
/// .px(KEYCAP_PAD_X).rounded_none()` box so `Esc` matches `↑↓` and `↵`.
fn picker_keycap_hint(theme: &Theme, key: &str, action: &str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .min_w(px(KEYCAP_H))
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

/// Returns `true` when `theme` is a dark preset.
fn is_dark_theme(theme: &Theme) -> bool {
    // Dark themes have a low luminance panel background.
    let bg = theme.bg_panel;
    let r = ((bg >> 16) & 0xff) as f32 / 255.0;
    let g = ((bg >> 8) & 0xff) as f32 / 255.0;
    let b = (bg & 0xff) as f32 / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b < 0.5
}

/// Build a dimmed scrim color from the theme's panel surface so the picker
/// backdrop reads as a translucent overlay in both dark and light themes,
/// using a theme token (zero hardcoded hex/RGB chrome colors).
fn scrim_rgba(theme: &Theme, alpha: f32) -> gpui::Rgba {
    let c = theme.bg_panel;
    gpui::Rgba {
        r: ((c >> 16) & 0xff) as f32 / 255.0,
        g: ((c >> 8) & 0xff) as f32 / 255.0,
        b: (c & 0xff) as f32 / 255.0,
        a: alpha,
    }
}
