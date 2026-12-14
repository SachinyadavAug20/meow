use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, Window, div, px,
};
use meow_engine::workspace::Workspace;

use crate::home_cat::{HomeCatAnimation, cat_element};
use crate::home_files::{recent_files_card, recent_files_header};
use crate::icons::{cat_paw_icon, search_icon};
use crate::theme::Theme;
use crate::view::EditorView;

/// Funny dev-cat taglines shown on the Home Screen.
const TAGLINES: &[&str] = &[
    "9 lives, 0 Electron processes.",
    "Purring at 120 FPS — your RAM can finally nap.",
    "Knocking bugs off the table since 2026.",
    "Zero bloat. Maximum meow.",
    "Written in Rust. Compiled faster than you can say meow.",
    "The editor that doesn't knock your files off the desk.",
];

/// Render the Home Screen dashboard — compact, fits a 700px-tall half-screen
/// with zero vertical clipping and generous whitespace.
pub fn render_home_screen(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    home_cat: &mut HomeCatAnimation,
) -> Div {
    let _ = theme;
    let tagline = TAGLINES[0];

    let (cat_el, _frame) = cat_element(home_cat);

    div()
        .flex()
        .flex_col()
        .items_center()
        .size_full()
        .bg(gpui::Background::from(gpui::rgb(theme.bg_editor)))
        // Generous top/bottom margins so nothing clips in a 700px half-screen.
        .py(px(20.0))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .child(cat_el)
                .child(
                    div()
                        .text_color(gpui::rgb(0xc0caf5))
                        .text_size(px(24.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("meow"),
                )
                .child(
                    div()
                        .text_color(gpui::rgb(0x565f89))
                        .text_size(px(12.0))
                        .child(tagline),
                ),
        )
        .child(
            div()
                .mt(px(24.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(action_pill_strip(cx)),
        )
        .child(
            div()
                .mt(px(24.0))
                .max_w(px(520.0))
                .w(px(520.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(10.0))
                .px(px(8.0))
                .py(px(8.0))
                .flex()
                .flex_col()
                .child(recent_files_header())
                .child(recent_files_card(workspace, cx)),
        )
        .child(
            div()
                .mt(px(24.0))
                .mb(px(40.0)) // bottom margin so footer never clips
                .text_size(px(11.0))
                .text_color(gpui::rgb(0x565f89))
                .child("meow v0.1  •  Native Rust + GPUI  •  q to quit".to_string()),
        )
}

/// Single-row action pill strip: 5 compact horizontal action pills.
fn action_pill_strip(cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_row()
        .gap(px(8.0))
        .child(action_pill(
            cx,
            "e",
            cat_paw_icon(14.0),
            "New file",
            "Create a new scratch buffer",
            |this, cx| {
                this.new_scratch(cx);
                this.session.vim.mode = meow_core::Mode::Normal;
            },
        ))
        .child(action_pill(
            cx,
            "f",
            search_icon(14.0),
            "Find file",
            "Open the fuzzy file picker",
            |this, cx| {
                this.open_file_picker(cx);
            },
        ))
        .child(action_pill(
            cx,
            "g",
            search_icon(14.0),
            "Live grep",
            "Open the live project grep",
            |this, cx| {
                this.open_live_grep(cx);
            },
        ))
        .child(action_pill(
            cx,
            "t",
            cat_paw_icon(14.0),
            "Explorer",
            "Open the file explorer sidebar",
            |this, cx| {
                this.toggle_sidebar(cx);
            },
        ))
        .child(action_pill(
            cx,
            "T",
            cat_paw_icon(14.0),
            "Tutor",
            "Open the interactive Neovim Tutor",
            |this, cx| {
                this.open_tutor_buffer(cx);
            },
        ))
}

/// A single compact action pill: keycap badge + icon + label.
fn action_pill<F>(
    cx: &mut gpui::Context<EditorView>,
    key: &str,
    icon: impl gpui::IntoElement,
    label: &str,
    _desc: &str,
    on_activate: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let key_div = div()
        .px(px(5.0))
        .py(px(1.5))
        .bg(gpui::Background::from(gpui::rgb(0x24283b)))
        .border_1()
        .border_color(gpui::rgb(0x3a3f55))
        .text_size(px(10.0))
        .text_color(gpui::rgb(0x7aa2f7))
        .font_weight(FontWeight::BOLD)
        .rounded(gpui::px(4.0))
        .child(key.to_string());

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(7.0))
        .bg(gpui::Background::from(gpui::rgb(0x202334)))
        .border_1()
        .border_color(gpui::rgb(0x292e42))
        .rounded(gpui::px(8.0))
        .cursor_pointer()
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(0x262b42))))
        .child(key_div)
        .child(icon)
        .child(
            div()
                .text_size(px(13.0))
                .text_color(gpui::rgb(0xc0caf5))
                .child(label.to_string()),
        );

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        on_activate(this, cx);
        cx.notify();
    };
    row.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    row
}
