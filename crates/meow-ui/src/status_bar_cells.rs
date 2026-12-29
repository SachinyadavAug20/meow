use crate::icons::git_branch_icon;
use crate::icons::render_file_icon;
use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, ICON_SM, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use std::path::Path;

pub(crate) fn status_mode_cell(
    mode_label: &str,
    mode_color: u32,
    is_layer_override: bool,
    theme: &Theme,
) -> Div {
    if is_layer_override {
        return div()
            .h_full()
            .px(px(CELL_PAD_X))
            .gap(px(6.0))
            .flex()
            .items_center()
            .bg(Background::from(gpui::rgb(theme.accent)))
            .border_r_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .child(
                div()
                    .text_color(gpui::rgb(theme.accent_fg()))
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(TEXT_CHROME))
                    .child(mode_label.to_uppercase()),
            );
    }
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .gap(px(6.0))
        .flex()
        .items_center()
        .bg(Background::from(gpui::rgb(theme.bg_hover)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .bg(Background::from(gpui::rgb(mode_color)))
                .rounded_none()
                .flex_shrink_0(),
        )
        .child(
            div()
                .text_color(gpui::rgb(mode_color))
                .font_weight(FontWeight::BOLD)
                .text_size(px(TEXT_CHROME))
                .child(mode_label.to_uppercase()),
        )
}

pub(crate) fn status_git_branch_cell(
    branch: &str,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .gap(px(5.0))
        .flex()
        .items_center()
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .child(
            div()
                .w(px(ICON_SM))
                .h(px(ICON_SM))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(git_branch_icon(ICON_SM, theme.fg_secondary)),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::MEDIUM)
                .child(branch.to_string()),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.open_branch_picker(mut_cx);
                mut_cx.stop_propagation();
            }),
        )
}

pub(crate) fn status_file_cell(filename: &str, dirty: bool, theme: &Theme) -> Div {
    let file_color = theme.file_dot_color(Path::new(filename));
    let mut el = div()
        .h_full()
        .px(px(CELL_PAD_X))
        .gap(px(6.0))
        .flex()
        .items_center()
        .min_w_0()
        .flex_1()
        .child(
            render_file_icon(filename, ICON_SM, false, theme)
                .text_color(gpui::rgb(file_color))
                .flex_shrink_0(),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(gpui::rgb(theme.fg_primary))
                .text_size(px(TEXT_CHROME))
                .child(filename.to_string()),
        );
    if dirty {
        el = el.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .bg(Background::from(gpui::rgb(theme.tab_dirty)))
                .rounded_none()
                .flex_shrink_0(),
        );
    }
    el
}

pub(crate) fn status_cursor_cell(
    line: usize,
    col: usize,
    line_count: usize,
    selected_chars: usize,
    cursor_count: usize,
    theme: &Theme,
) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .min_w(px(76.0))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .font_family(theme.code_font.clone())
                .child(if line_count > 0 {
                    let mut label = if selected_chars > 0 {
                        format!("Ln {}, Col {} ({selected_chars} selected)", line, col)
                    } else {
                        format!("Ln {}, Col {}", line, col)
                    };
                    if cursor_count > 1 {
                        label.push_str(&format!("  [{cursor_count} cursors]"));
                    }
                    label
                } else {
                    String::new()
                }),
        )
}

pub(crate) fn status_wrap_cell(cx: &mut Context<EditorView>, theme: &Theme, wrap: bool) -> Div {
    let label = if wrap { "WRAP" } else { "NOWRAP" };
    let is_active = wrap;
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(if is_active {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.fg_muted)
                })
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::BOLD)
                .cursor_pointer()
                .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
                .child(label)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.session.workspace.wrap = !this.session.workspace.wrap;
                        cx.notify();
                        cx.stop_propagation();
                    }),
                ),
        )
}

pub(crate) fn status_language_cell(language_str: &str, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .pr(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .child(language_str.to_string()),
        )
}

pub(crate) fn status_preview_meta_cell(meta: &str, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .pr(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(meta.to_string())
}
