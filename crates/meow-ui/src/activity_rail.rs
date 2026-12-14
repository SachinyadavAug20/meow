use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, Window, div,
    px,
};

use crate::icons::{book_open_icon, chevron_right, folder_icon, search_icon};
use crate::theme::Theme;
use crate::view::EditorView;

/// Width of the slim left activity rail.
pub const RAIL_WIDTH: f32 = 44.0;

/// Icon size used inside rail buttons.
const RAIL_ICON_SIZE: f32 = 18.0;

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
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    div()
        .w(px(RAIL_WIDTH))
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_rail)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .flex_col()
        .min_h_0()
        .child(render_rail_logo(theme, cx))
        .child(render_rail_spacer())
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .gap(px(6.0))
                .px(px(6.0))
                .py(px(10.0))
                .child(rail_button(
                    cx,
                    theme,
                    RailDest::Explorer,
                    folder_icon("files", RAIL_ICON_SIZE),
                    active == Some(RailDest::Explorer),
                    "Explorer",
                    "Ctrl+f",
                ))
                .child(rail_button(
                    cx,
                    theme,
                    RailDest::LiveGrep,
                    search_icon(RAIL_ICON_SIZE),
                    active == Some(RailDest::LiveGrep),
                    "Live Grep",
                    "Ctrl+g",
                ))
                .child(rail_button(
                    cx,
                    theme,
                    RailDest::FileFinder,
                    chevron_right(RAIL_ICON_SIZE),
                    active == Some(RailDest::FileFinder),
                    "Find File",
                    "Ctrl+p",
                ))
                .child(rail_button(
                    cx,
                    theme,
                    RailDest::Tutor,
                    book_open_icon(RAIL_ICON_SIZE),
                    active == Some(RailDest::Tutor),
                    "Tutor",
                    ":Tutor",
                )),
        )
        .child(render_rail_footer(theme))
}

/// Top of rail: crisp geometric meow cat logo button (click toggles Home Screen).
fn render_rail_logo(theme: &Theme, cx: &mut Context<EditorView>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(6.0))
        .py(px(10.0))
        .cursor_pointer()
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_elevated))))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.session.workspace.home_screen = !this.session.workspace.home_screen;
                cx.notify();
            }),
        )
        .child(crate::icons::cat_logo(20.0))
}

/// Flex spacer that pushes bottom content down.
fn render_rail_spacer() -> Div {
    div().flex_1()
}

/// Bottom of rail: subtle version / settings indicator.
fn render_rail_footer(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(6.0))
        .py(px(10.0))
        .text_xs()
        .text_color(gpui::rgb(theme.border_focus))
        .child("meow")
}

/// A single rail icon button: centered 18px icon with hover/active states.
fn rail_button(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    dest: RailDest,
    icon: impl gpui::IntoElement,
    active: bool,
    _title: &str,
    _key: &str,
) -> Div {
    let mut btn = div()
        .w(px(32.0))
        .h(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(gpui::px(8.0))
        .cursor_pointer()
        .flex_shrink_0()
        .child(icon)
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_elevated))));

    if active {
        btn = btn
            .bg(Background::from(gpui::rgb(theme.bg_selected)))
            .border_l_2()
            .border_color(gpui::rgb(theme.accent));
    }

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        match dest {
            RailDest::Explorer => {
                // Open the sidebar next to the Home Screen — do not hide it.
                this.session.workspace.toggle_sidebar();
            }
            RailDest::LiveGrep => {
                this.session.workspace.home_screen = false;
                this.session.vim.mode = meow_core::Mode::LiveGrep;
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
    btn
}
