//! Source Control sidebar row rendering.
//!
//! Renders individual file rows (status char, clickable path, stage/unstage
//! micro-button) and section headers (STAGED / CHANGES).

use crate::{
    theme::Theme,
    tokens::{ICON_SM, SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use meow_engine::git_panel::GitFileEntry;

/// Render one file section (STAGED or CHANGES) with a header and rows.
pub(crate) fn render_git_section(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    _view: &mut EditorView,
    title: String,
    entries: &[GitFileEntry],
    is_staged: bool,
) -> Div {
    let has_entries = !entries.is_empty();
    let section_title = div()
        .flex_shrink_0()
        .text_size(px(TEXT_MICRO))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(theme.fg_muted))
        .px(px(SPACE_MD))
        .child(title);

    if !has_entries {
        return div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(section_title)
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(SPACE_MD))
                    .py(px(4.0))
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(if is_staged {
                        "No staged changes"
                    } else {
                        "No unstaged changes"
                    }),
            );
    }

    let rows: Vec<Div> = entries
        .iter()
        .map(|entry| render_git_row(theme, cx, _view, entry, is_staged))
        .collect();

    div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .child(section_title)
        .child(div().flex_1().min_h_0().children(rows))
}

/// Render a single file row: status char, clickable path, stage/unstage micro-button.
fn render_git_row(
    theme: &Theme,
    cx: &mut Context<EditorView>,
    _view: &mut EditorView,
    entry: &GitFileEntry,
    is_staged: bool,
) -> Div {
    let status_color = match entry.status {
        'M' => theme.warning,
        'A' => theme.success,
        'D' => theme.error,
        '?' => theme.fg_muted,
        _ => theme.fg_secondary,
    };
    let action_label = if is_staged { "−" } else { "+" };

    let path_for_open = entry.path.clone();
    let path = entry.path.clone();
    let is_staged_flag = is_staged;

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .py(px(2.0))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .child(
            div()
                .flex_shrink_0()
                .w(px(ICON_SM))
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(status_color))
                .child(entry.status.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(path.clone()),
        )
        .child(
            div()
                .flex_shrink_0()
                .h(px(18.0))
                .w(px(22.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_primary))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .rounded_none()
                .cursor_pointer()
                .child(action_label)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        if is_staged_flag {
                            this.git_unstage_file(&path, mut_cx);
                        } else {
                            this.git_stage_file(&path, mut_cx);
                        }
                        mut_cx.stop_propagation();
                    }),
                ),
        )
        // Clicking the row (not the micro-button) opens the file.
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let abs = this
                    .session
                    .workspace
                    .root_dir
                    .as_deref()
                    .map(|r| r.join(&path_for_open))
                    .unwrap_or_else(|| std::path::PathBuf::from(&path_for_open));
                this.open_file_at(abs.clone(), 0, 0, mut_cx);
                mut_cx.stop_propagation();
            }),
        )
}
