//! Home Screen buttons and shortcut chips, split out of `home_screen.rs` to
//! keep that file well under the 300 LOC cap.

use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Styled, Window, div, px,
};

use crate::icons::{plus_icon, render_folder_icon};
use crate::theme::Theme;
use crate::tokens::{ICON_MD, KEYCAP_FONT, KEYCAP_H, TEXT_CHROME, TEXT_UI};
use crate::view::EditorView;
use meow_engine::config::global_config_path;

/// Open the global (user) settings config file in a new tab.
fn view_open_settings(this: &mut EditorView, cx: &mut Context<EditorView>) {
    this.open_config_file(global_config_path(), cx);
}

/// Primary button: Open Folder (mint fill, dark semibold text).
pub(crate) fn open_folder_button(theme: &Theme, cx: &mut Context<EditorView>) -> impl IntoElement {
    let mut btn = div()
        .id("home-btn-open-folder")
        .flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .px(px(16.0))
        .py(px(10.0))
        .h(px(34.0))
        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
        .rounded_none()
        .cursor_pointer()
        .text_size(px(TEXT_UI))
        .font_weight(FontWeight::SEMIBOLD)
        // Ink on the solid accent fill: dark on bright accents, white on deep
        // ones (GitHub Light blue, Solarized blue) — never a fixed hex.
        .text_color(gpui::rgb(theme.accent_fg()))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.accent))))
        .child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(render_folder_icon("folder", false, ICON_MD, true, theme)),
        )
        .child("Open Folder");

    let handler = move |_this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut Context<EditorView>| {
        let options = gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        };
        let receiver = cx.prompt_for_paths(options);
        let _weak = cx.weak_entity();
        cx.spawn(async move |_this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
                && let Some(view) = _this.upgrade()
            {
                view.update(cx, |view, cx| {
                    view.apply_workspace_root(&path, cx);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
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
        .h(px(34.0))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .text_size(px(TEXT_UI))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
        .child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(plus_icon(ICON_MD).text_color(gpui::rgb(theme.fg_primary))),
        )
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
    Settings,
    KeyboardShortcuts,
}

/// Direct-access shortcut badge: mini keycap chip matching the unified
/// keycap language used across `modal_shell.rs` footer hints.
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
        .px(px(8.0))
        .py(px(2.0))
        .h(px(28.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_secondary))
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.fg_primary))
        })
        .child(
            div()
                .w(px(KEYCAP_H))
                .h(px(KEYCAP_H))
                .flex()
                .items_center()
                .justify_center()
                .rounded_none()
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .border_1()
                .border_color(gpui::rgb(theme.border))
                .text_size(px(KEYCAP_FONT))
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::SEMIBOLD)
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
            HomeShortcut::Settings => {
                this.session.workspace.home_screen = false;
                view_open_settings(this, cx);
            }
            HomeShortcut::KeyboardShortcuts => {
                this.session.workspace.home_screen = false;
                crate::overlays_keybindings::open_keybindings_sheet(this, cx);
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
