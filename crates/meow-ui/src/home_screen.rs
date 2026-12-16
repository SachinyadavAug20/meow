use gpui::{
    Div, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use meow_engine::workspace::Workspace;

use crate::icons::{folder_icon, live_grep_icon, plus_icon, search_icon, tutor_icon};
use crate::theme::Theme;
use crate::view::EditorView;

/// "Recent & Workspace Files" section header.
pub fn recent_files_header(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(8.0))
        .py(px(6.0))
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.foreground))
        .font_weight(FontWeight::BOLD)
        .child("Recent & Workspace Files")
}

/// Render the Home Screen dashboard inside the Main Workspace Panel.
///
/// Clean, razor-sharp minimal brand mark with a centered layout, crisp
/// action pills, and a recent files card. No animated cat — just a clean
/// geometric cat logo emblem.
pub fn render_home_screen(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .flex_1()
        .min_h_0()
        .w_full()
        .id("home-scroll")
        .overflow_y_scroll()
        .px(px(24.0))
        .py(px(20.0))
        .gap(px(12.0))
        .child(
            // Emblem tile: 64×64 dark rounded square with the geometric cat logo.
            div()
                .w(px(64.0))
                .h(px(64.0))
                .rounded(px(16.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_active))
                .flex()
                .items_center()
                .justify_center()
                .child(crate::icons::cat_logo(56.0)),
        )
        .child(
            div()
                .text_size(px(26.0))
                .text_color(gpui::rgb(theme.foreground))
                .font_weight(FontWeight::SEMIBOLD)
                .child("meow"),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Native Rust + GPUI  •  Fast, Minimal, Modal"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(action_pill_strip(cx, theme)),
        )
        .child(
            div()
                .w_full()
                .max_w(px(520.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(10.0))
                .px(px(8.0))
                .py(px(8.0))
                .flex()
                .flex_col()
                .child(recent_files_header(theme))
                .child(crate::home_files::recent_files_card(workspace, cx, theme)),
        )
        // Breathing room above the status bar so the home content never
        // collides with or clips behind it at 1280x720 (esp. with explorer open).
        .child(div().h(px(24.0)).flex_1())
}

/// Single-row action pill strip: 5 compact horizontal action pills.
/// Kept tight (6px gap) so all five fit on one line even with the Explorer
/// sidebar open at 1280x720 — no awkward single-pill wrapping.
fn action_pill_strip(cx: &mut gpui::Context<EditorView>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .justify_center()
        .gap(px(6.0))
        .child(action_pill(
            cx,
            theme,
            "home-pill-new",
            "e",
            plus_icon(14.0),
            "New file",
            "Create a new scratch buffer",
            |this, cx| {
                this.new_scratch(cx);
                this.session.vim.mode = meow_core::Mode::Normal;
            },
        ))
        .child(action_pill(
            cx,
            theme,
            "home-pill-find",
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
            theme,
            "home-pill-grep",
            "g",
            live_grep_icon(14.0),
            "Live grep",
            "Open the live project grep",
            |this, cx| {
                this.open_live_grep(cx);
            },
        ))
        .child(action_pill(
            cx,
            theme,
            "home-pill-explorer",
            "t",
            folder_icon("files", 14.0),
            "Explorer",
            "Open the file explorer sidebar",
            |this, cx| {
                this.toggle_sidebar(cx);
            },
        ))
        .child(action_pill(
            cx,
            theme,
            "home-pill-tutor",
            "T",
            tutor_icon(14.0),
            "Tutor",
            "Open the interactive Neovim Tutor",
            |this, cx| {
                this.open_tutor_buffer(cx);
            },
        ))
}

/// A single compact action pill: keycap badge + icon + label.
#[allow(clippy::too_many_arguments)]
fn action_pill<F>(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    key: &str,
    icon: impl gpui::IntoElement,
    label: &str,
    _desc: &str,
    on_activate: F,
) -> impl gpui::IntoElement
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let key_div = div()
        .px(px(5.0))
        .py(px(1.5))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(10.0))
        .text_color(gpui::rgb(theme.accent))
        .font_weight(FontWeight::BOLD)
        .rounded(gpui::px(4.0))
        .child(key.to_string());

    let mut row = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(6.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(8.0))
        .cursor_pointer()
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
        .child(key_div)
        .child(icon)
        .child(
            div()
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.foreground))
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
