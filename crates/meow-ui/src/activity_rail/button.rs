//! A single rail icon button — extracted from `activity_rail.rs` to stay under
//! the 300 LOC cap.

use crate::theme::Theme;
use crate::tokens::{ACCENT_STRIPE, ICON_RAIL, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Background, Context, InteractiveElement, MouseButton, ParentElement, Styled, Window, div, px,
    transparent_black,
};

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
pub fn rail_button(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    dest: crate::activity_rail::RailDest,
    label: &'static str,
    icon: impl Fn(u32) -> gpui::Svg,
    active: bool,
    hovered: bool,
) -> impl gpui::IntoElement {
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
        .w(px(crate::tokens::RAIL_W))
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
            crate::activity_rail::RailDest::Explorer => {
                this.toggle_sidebar(cx);
            }
            crate::activity_rail::RailDest::LiveGrep => {
                this.open_live_grep(cx);
            }
            crate::activity_rail::RailDest::FileFinder => {
                this.session.workspace.home_screen = false;
                this.session.vim.mode = meow_core::Mode::FilePicker;
            }
            crate::activity_rail::RailDest::Tutor => {
                this.session.workspace.home_screen = false;
                this.session.vim.mode = meow_core::Mode::Normal;
                this.open_tutor_buffer(cx);
            }
            crate::activity_rail::RailDest::Git => {
                this.git_sidebar.open = !this.git_sidebar.open;
                if this.git_sidebar.open {
                    this.session.workspace.sidebar_open = false;
                    this.session.workspace.outline_open = false;
                    this.focus_git_commit(cx);
                    this.refresh_git_snapshot(cx);
                } else {
                    this.focus_editor_pane();
                }
            }
            crate::activity_rail::RailDest::Outline => {
                this.toggle_outline(cx);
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
