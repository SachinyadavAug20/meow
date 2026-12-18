//! Home Screen buttons and shortcut chips, split out of `home_screen.rs` to
//! keep that file well under the 300 LOC cap.

use gpui::{
    Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled,
    Window, div, px,
};

use crate::icons::{plus_icon, render_folder_icon};
use crate::theme::Theme;
use crate::tokens::{RADIUS_MD, RADIUS_SM};
use crate::view::EditorView;

/// Primary button: Open Folder (mint fill, dark semibold text).
pub(crate) fn open_folder_button(theme: &Theme, cx: &mut Context<EditorView>) -> impl IntoElement {
    let mut btn = div()
        .id("home-btn-open-folder")
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .px(px(18.0))
        .py(px(10.0))
        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
        .rounded(gpui::px(RADIUS_MD))
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        // Ink on the solid accent fill: dark on bright accents, white on deep
        // ones (GitHub Light blue, Solarized blue) — never a fixed hex.
        .text_color(gpui::rgb(theme.accent_fg()))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.accent))))
        .child(render_folder_icon("folder", false, 15.0, true, theme))
        .child("Open Folder");

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut Context<EditorView>| {
        this.open_file_picker(cx);
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    btn
}

/// Secondary button: New File (elevated surface, 1px border). Renders a single
/// `+` icon once — never `+ + New File`.
pub(crate) fn new_file_button(theme: &Theme, cx: &mut Context<EditorView>) -> impl IntoElement {
    let mut btn = div()
        .id("home-btn-new-file")
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(16.0))
        .py(px(10.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(RADIUS_MD))
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
        .child(plus_icon(14.0).text_color(gpui::rgb(theme.fg_primary)))
        .child("New File");

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut Context<EditorView>| {
        this.new_scratch(cx);
        this.session.vim.mode = meow_core::Mode::Normal;
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    btn
}

/// Which action a Home Screen shortcut chip performs when clicked.
pub(crate) enum HomeShortcut {
    FindFile,
    LiveGrep,
    Tutor,
}

/// Direct-access shortcut badge: muted icon chip with a single-letter label.
/// Clicking it runs the same action as pressing the letter on the Home Screen.
pub(crate) fn shortcut_badge(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    id: &'static str,
    key: &str,
    label: &str,
    action: HomeShortcut,
) -> gpui::Stateful<Div> {
    let key = key.to_string();
    let label = label.to_string();
    let mut badge = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(6.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(RADIUS_SM))
        .cursor_pointer()
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_secondary))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(key),
        )
        .child(label);

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut Context<EditorView>| {
        match action {
            HomeShortcut::FindFile => this.open_file_picker(cx),
            HomeShortcut::LiveGrep => this.open_live_grep(cx),
            HomeShortcut::Tutor => {
                this.session.workspace.home_screen = false;
                this.session.vim.mode = meow_core::Mode::Normal;
                this.open_tutor_buffer(cx);
            }
        }
        cx.stop_propagation();
        cx.notify();
    };
    badge
        .interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    badge
}
