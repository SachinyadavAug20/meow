//! Activity rail — slim left navigation column (44px wide).
//! `rail_button` is extracted to `activity_rail_button.rs` to stay under the
//! 300 LOC cap.

use crate::activity_rail::button::rail_button;
use crate::icons::{
    book_open_icon, file_search_icon, git_branch_icon, outline_icon, render_folder_icon,
    search_icon, settings_icon,
};
use crate::theme::Theme;
use crate::tokens::{ACCENT_STRIPE, ICON_MD, ICON_RAIL};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    div, px,
};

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
    Outline,
    LiveGrep,
    FileFinder,
    Tutor,
    Git,
}

/// Render the slim left activity icon rail (44px wide).
/// `show_logo_bottom_border` is `false` only on the Home Screen (no Explorer
/// header or Tab Bar below the logo), so the `border_b_1()` doesn't leave a
/// stray 44px horizontal stub dead-ending into empty space.
pub fn render_activity_rail(
    active: Option<RailDest>,
    hovered_rail: Option<RailDest>,
    theme_picker_open: bool,
    show_logo_bottom_border: bool,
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
        .child(render_rail_logo(show_logo_bottom_border, theme, cx))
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
                ))
                .child(rail_button(
                    cx,
                    theme,
                    "rail-btn-git",
                    RailDest::Git,
                    "Source Control",
                    |color| git_branch_icon(ICON_RAIL, color),
                    active == Some(RailDest::Git),
                    hovered_rail == Some(RailDest::Git),
                ))
                .child(rail_button(
                    cx,
                    theme,
                    "rail-btn-outline",
                    RailDest::Outline,
                    "Outline",
                    |color| outline_icon(ICON_RAIL, color),
                    active == Some(RailDest::Outline),
                    hovered_rail == Some(RailDest::Outline),
                )),
        )
        .child(render_rail_spacer())
        .child(render_rail_theme_button(theme_picker_open, theme, cx))
}

/// Top of rail: crisp geometric meow cat logo button (click toggles Home Screen).
/// Locked to `w(px(RAIL_W)).h(px(HEADER_ROW_H))` = 44×34.
fn render_rail_logo(
    show_bottom_border: bool,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let mut btn = div()
        .id("rail-logo")
        .w(px(RAIL_WIDTH))
        .h(px(RAIL_LOGO_H))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_elevated))))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.session.workspace.home_screen = !this.session.workspace.home_screen;
                cx.notify();
            }),
        )
        .child(crate::icons::cat_logo_for_theme(22.0, theme));
    if show_bottom_border {
        btn = btn
            .border_b_1()
            .border_color(gpui::rgb(theme.border_subtle));
    }
    btn
}

/// Theme / Palette button: gear icon near the bottom of the rail that opens the
/// live-preview Theme Picker in one click.
/// Locked to `w(px(RAIL_W)).h(px(STATUS_BAR_H))` = 44×26 with `border_t_1()` so
/// the top hairline aligns pixel-for-pixel with the Status Bar's `border_t_1()`.
/// Centers a 14px Settings gear icon inside.
fn render_rail_theme_button(
    theme_picker_open: bool,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> impl IntoElement {
    let is_active = theme_picker_open;
    let mut btn = div()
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
        .bg(if is_active {
            Background::from(gpui::rgb(theme.bg_active))
        } else {
            Background::from(gpui::rgb(theme.bg_panel))
        })
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
        .child(settings_icon(
            ICON_MD,
            if is_active {
                theme.accent
            } else {
                theme.fg_secondary
            },
        ))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.session.workspace.home_screen = false;
                this.theme_picker_open(cx);
                cx.notify();
            }),
        );
    if is_active {
        btn = btn
            .border_l(px(ACCENT_STRIPE))
            .border_color(gpui::rgb(theme.accent));
    }
    btn
}

/// Flex spacer that pushes bottom content down.
fn render_rail_spacer() -> Div {
    div().flex_1()
}
