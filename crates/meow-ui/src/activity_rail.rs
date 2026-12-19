use gpui::{
    Background, Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    Window, div, px, transparent_black,
};

use crate::icons::{
    book_open_icon, file_search_icon, render_folder_icon, search_icon, settings_icon,
};
use crate::theme::Theme;
use crate::tokens::{ACCENT_STRIPE, ICON_MD, ICON_RAIL, TEXT_CHROME};
use crate::view::EditorView;

/// Width of the slim left activity rail.
pub const RAIL_WIDTH: f32 = crate::tokens::RAIL_W;

/// Rail logo cell height — locked to `HEADER_ROW_H` so the top seam aligns
/// pixel-for-pixel with the Tab Bar and Explorer header across the whole window.
const RAIL_LOGO_H: f32 = crate::tokens::HEADER_ROW_H;

/// Rail bottom settings button height — locked to `STATUS_BAR_H` so the bottom
/// seam aligns pixel-for-pixel with the Status Bar across the whole window.
const RAIL_SETTINGS_H: f32 = crate::tokens::STATUS_BAR_H;
/// Rail navigation destinations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailDest {
    Explorer,
    LiveGrep,
    FileFinder,
    Tutor,
}

/// Render the slim left activity icon rail (44px wide).
pub fn render_activity_rail(
    active: Option<RailDest>,
    hovered_rail: Option<RailDest>,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    div()
        .w(px(RAIL_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_rail)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_rail_logo(theme, cx))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(2.0))
                .py(px(6.0))
                .child(rail_button(
                    cx,
                    theme,
                    "rail-btn-explorer",
                    RailDest::Explorer,
                    "Explorer",
                    |color| {
                        render_folder_icon("folder", false, ICON_RAIL, false, theme)
                            .text_color(gpui::rgb(color))
                    },
                    active == Some(RailDest::Explorer),
                    hovered_rail == Some(RailDest::Explorer),
                ))
                .child(rail_button(
                    cx,
                    theme,
                    "rail-btn-grep",
                    RailDest::LiveGrep,
                    "Grep",
                    |color| search_icon(ICON_RAIL, color),
                    active == Some(RailDest::LiveGrep),
                    hovered_rail == Some(RailDest::LiveGrep),
                ))
                .child(rail_button(
                    cx,
                    theme,
                    "rail-btn-finder",
                    RailDest::FileFinder,
                    "Files",
                    |color| file_search_icon(ICON_RAIL, color),
                    active == Some(RailDest::FileFinder),
                    hovered_rail == Some(RailDest::FileFinder),
                ))
                .child(rail_button(
                    cx,
                    theme,
                    "rail-btn-tutor",
                    RailDest::Tutor,
                    "Tutor",
                    |color| book_open_icon(ICON_RAIL, color),
                    active == Some(RailDest::Tutor),
                    hovered_rail == Some(RailDest::Tutor),
                )),
        )
        .child(render_rail_spacer())
        .child(render_rail_theme_button(theme, cx))
}

/// Top of rail: crisp geometric meow cat logo button (click toggles Home Screen).
/// Locked to `w(px(RAIL_W)).h(px(HEADER_ROW_H))` = 44×34 with `border_b_1()` so
/// the bottom hairline aligns pixel-for-pixel with the Tab Bar and Explorer
/// header `border_b_1()`.
fn render_rail_logo(theme: &Theme, cx: &mut Context<EditorView>) -> impl IntoElement {
    div()
        .id("rail-logo")
        .w(px(RAIL_WIDTH))
        .h(px(RAIL_LOGO_H))
        .flex()
        .items_center()
        .justify_center()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_elevated))))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.session.workspace.home_screen = !this.session.workspace.home_screen;
                cx.notify();
            }),
        )
        .child(crate::icons::cat_logo_for_theme(22.0, theme))
}

/// Theme / Palette button: gear icon near the bottom of the rail that opens the
/// live-preview Theme Picker in one click.
/// Locked to `w(px(RAIL_W)).h(px(STATUS_BAR_H))` = 44×26 with `border_t_1()` so
/// the top hairline aligns pixel-for-pixel with the Status Bar's `border_t_1()`.
/// Centers a 14px Settings gear icon inside.
fn render_rail_theme_button(theme: &Theme, cx: &mut Context<EditorView>) -> impl IntoElement {
    div()
        .id("rail-btn-theme")
        .w(px(RAIL_WIDTH))
        .h(px(RAIL_SETTINGS_H))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .cursor_pointer()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child(settings_icon(ICON_MD, theme.accent))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.session.workspace.home_screen = false;
                this.theme_picker_open(cx);
                cx.notify();
            }),
        )
}
/// Flex spacer that pushes bottom content down.
fn render_rail_spacer() -> Div {
    div().flex_1()
}

/// A single rail icon button: centered icon with hover/active states.
/// Each button is an exact `w(px(RAIL_W)).h(px(40.0))` = 44×40 box spanning
/// the full rail width (`w_full()`), with the icon centered in a fixed
/// `16×16` flex box so the 2px left active stripe never visually shifts the
/// icon relative to inactive icons.
/// Active: crisp 2px left accent stripe (`theme.accent`) flush with `x = 0`,
/// painted absolutely so it never affects horizontal icon centering.
/// Inactive icons sit at muted `fg_muted` and brighten on hover.
/// Shows a floating tooltip pill to the right of the rail ONLY while hovered,
/// so it never clutters or clips inside the 44px rail.
#[allow(clippy::too_many_arguments)]
fn rail_button(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    dest: RailDest,
    label: &'static str,
    icon: impl Fn(u32) -> gpui::Svg,
    active: bool,
    hovered: bool,
) -> impl IntoElement {
    let icon_color = if active {
        theme.accent
    } else if hovered {
        theme.fg_primary
    } else {
        theme.fg_muted
    };

    // The icon lives in a fixed 16×16 box so it stays centered no matter the
    // active stripe. Wrapping in a relative container lets us absolutely
    // position the 2px left stripe without nudging the icon.
    let icon_box = div()
        .w(px(ICON_RAIL))
        .h(px(ICON_RAIL))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon(icon_color));

    let mut btn = div()
        .id(id)
        .w(px(RAIL_WIDTH))
        .h(px(40.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .cursor_pointer()
        .flex_shrink_0()
        .relative()
        // Reserve the 2px active stripe on every row (transparent by default)
        // so rows never shift horizontally when they become active.
        .border_l(px(ACCENT_STRIPE))
        .border_color(transparent_black())
        .child(icon_box);

    // Active: soft tint + crisp 2px accent stripe flush at x = 0.
    if active {
        let mut c = gpui::rgb(theme.accent);
        c.a = 0.12;
        btn = btn
            .bg(Background::from(c))
            .border_l(px(ACCENT_STRIPE))
            .border_color(gpui::rgb(theme.accent));
    } else if hovered {
        btn = btn.bg(Background::from(gpui::rgb(theme.bg_hover)));
    }

    // Tooltip pill, rendered only while this button is hovered.
    if hovered {
        btn = btn.child(
            div()
                .absolute()
                .left(px(38.0))
                .top(px(8.0))
                .px(px(7.0))
                .py(px(3.0))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border))
                .rounded_none()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(label.to_string()),
        );
    }

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        match dest {
            RailDest::Explorer => {
                // The view-level toggle owns the 3-state behavior (open +
                // init explorer + focus, focus, close) — the raw workspace
                // flag toggle would open an uninitialized sidebar.
                this.toggle_sidebar(cx);
            }
            RailDest::LiveGrep => {
                this.open_live_grep(cx);
            }
            RailDest::FileFinder => {
                this.session.workspace.home_screen = false;
                this.session.vim.mode = meow_core::Mode::FilePicker;
            }
            RailDest::Tutor => {
                this.session.workspace.home_screen = false;
                this.session.vim.mode = meow_core::Mode::Normal;
                this.open_tutor_buffer(cx);
            }
        }
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    // Track hover state so the tooltip pill appears only on hover.
    btn.interactivity()
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.hovered_rail = Some(dest);
            } else if this.hovered_rail == Some(dest) {
                this.hovered_rail = None;
            }
            cx.notify();
        }));
    btn
}
