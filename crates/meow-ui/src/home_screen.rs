use gpui::{
    Div, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use meow_engine::workspace::Workspace;

use crate::icons::{cat_logo, plus_icon};
use crate::theme::Theme;
use crate::tokens::{RADIUS_LG, RADIUS_MD, RADIUS_SM, SPACE_MD};
use crate::view::EditorView;

/// "Recent & Workspace Files" section header.
pub fn recent_files_header(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .px(px(8.0))
        .py(px(6.0))
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .font_weight(FontWeight::SEMIBOLD)
        .child("RECENT & WORKSPACE FILES")
        .child(div().text_size(px(11.0)).child("0 files"))
}

/// Render the Home Screen dashboard as a balanced two-column layout:
///
/// Left column (300px): brand icon, wordmark, purpose statement, primary
/// action row, direct-access shortcuts.
/// Right column (flexible): Recent & Workspace Files history card.
pub fn render_home_screen(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w_full()
        .id("home-scroll")
        .overflow_y_scroll()
        .px(px(24.0))
        .py(px(20.0))
        .gap(px(32.0))
        .child(
            // Centered hero container: max 860px, vertically/horizontally
            // centered, split into left branding column and right history column.
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(40.0))
                        .max_w(px(860.0))
                        .w_full()
                        .min_w_0()
                        .child(left_column(theme, cx))
                        .child(right_column(workspace, theme, cx)),
                ),
        )
        // Breathing room above the status bar.
        .child(div().h(px(24.0)).flex_1())
}

/// Left Branding & Action Column (300px).
fn left_column(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(20.0))
        .w(px(300.0))
        .flex_shrink_0()
        .child(
            // 72px Mint Cat-Terminal brand icon.
            div()
                .flex()
                .items_center()
                .justify_center()
                .child(cat_logo(72.0)),
        )
        .child(
            div()
                .text_size(px(34.0))
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::BOLD)
                .child("meow"),
        )
        .child(
            div()
                .text_size(px(14.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Code with intention."),
        )
        .child(
            // Primary Action Row.
            div()
                .mt(px(24.0))
                .flex()
                .flex_row()
                .gap(px(10.0))
                .child(open_folder_button(theme, cx))
                .child(new_file_button(theme, cx)),
        )
        .child(
            // Direct Access Shortcuts.
            div()
                .mt(px(14.0))
                .flex()
                .flex_row()
                .gap(px(10.0))
                .child(shortcut_badge(theme, "f", "Find file"))
                .child(shortcut_badge(theme, "g", "Live grep"))
                .child(shortcut_badge(theme, "T", "Tutor")),
        )
}

/// Primary button: Open Folder (mint fill, dark semibold text).
fn open_folder_button(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> impl IntoElement {
    let mut btn = div()
        .id("home-btn-open-folder")
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(16.0))
        .py(px(10.0))
        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
        .rounded(gpui::px(RADIUS_MD))
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(0x10131B))
        .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.accent))))
        .child(plus_icon(14.0))
        .child("Open Folder");

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        this.open_file_picker(cx);
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    btn
}

/// Secondary button: + New File (elevated surface, 1px border).
fn new_file_button(theme: &Theme, cx: &mut gpui::Context<EditorView>) -> impl IntoElement {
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
        .child(plus_icon(14.0))
        .child("+ New File");

    let handler = move |this: &mut EditorView,
                        _event: &gpui::MouseDownEvent,
                        _window: &mut Window,
                        cx: &mut gpui::Context<EditorView>| {
        this.new_scratch(cx);
        this.session.vim.mode = meow_core::Mode::Normal;
        cx.notify();
    };
    btn.interactivity()
        .on_mouse_down(MouseButton::Left, cx.listener(handler));
    btn
}

/// Direct-access shortcut badge: muted icon chip with a single-letter label.
fn shortcut_badge(theme: &Theme, key: &str, label: &str) -> impl IntoElement {
    let key = key.to_string();
    let label = label.to_string();
    div()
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
        .child(label)
}

/// Right Workspace History Column (flexible, min 340px).
fn right_column(workspace: &Workspace, theme: &Theme, cx: &mut gpui::Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .flex_1()
        .min_w(px(340.0))
        .min_h_0()
        .child(
            div()
                .flex()
                .flex_col()
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded(gpui::px(RADIUS_LG))
                .p(px(SPACE_MD))
                .child(recent_files_header(theme))
                .child(crate::home_files::recent_files_card(workspace, cx, theme)),
        )
}
