//! Bottom-drawer TODOs tab: workspace TODO/FIXME/HACK/BUG comments with
//! click-to-jump and a 1-click "Solve with Luna" action.
//!
//! Sharp `0px` grid throughout: tag pills, truncated comment text, and a
//! `rel_path:line` locator on every row.

use crate::view::view_nav_history::push_jump;
use crate::{
    luna::composer_input::send_luna_message,
    luna::dock::toggle_luna,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_core::Position;
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::luna::LunaMode;
use meow_engine::todo_scanner::{TodoItem, TodoTag};
use std::path::Path;
use std::path::PathBuf;

/// Render the TODOs tab body of the bottom drawer.
pub(crate) fn render_todos_panel(
    view: &mut EditorView,
    theme: &crate::theme::Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let root = view.session.workspace.root_dir.clone().unwrap_or_default();
    let todos = &view.runner.todos;
    let loading = view.runner.todos_loading;

    let header = div()
        .h(px(26.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_strong))
        .child(
            div()
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.fg_primary))
                .child(if loading {
                    "Scanning TODOs…".to_string()
                } else if todos.is_empty() {
                    "No TODOs found".to_string()
                } else {
                    format!("{} TODOs", todos.len())
                }),
        )
        .child(div().flex_1())
        .child(
            div()
                .h(px(20.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .px(px(SPACE_MD))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .rounded_none()
                .cursor_pointer()
                .child("Refresh")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.runner.todos_loading = true;
                        this.runner.todos.clear();
                        this.start_todo_scan(mut_cx);
                        mut_cx.stop_propagation();
                        mut_cx.notify();
                    }),
                ),
        );

    let body = if loading {
        div()
            .id("todos-loading")
            .flex_1()
            .min_h_0()
            .bg(Background::from(gpui::rgb(theme.background)))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_muted))
            .p(px(SPACE_MD))
            .child("Scanning workspace for TODOs…")
    } else if todos.is_empty() {
        div()
            .id("todos-empty")
            .flex_1()
            .min_h_0()
            .bg(Background::from(gpui::rgb(theme.background)))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_muted))
            .p(px(SPACE_MD))
            .child("No TODO / FIXME / HACK / NOTE / BUG comments found in the workspace.")
    } else {
        div()
            .id("todos-list")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .bg(Background::from(gpui::rgb(theme.background)))
            .children(
                todos
                    .iter()
                    .enumerate()
                    .map(|(i, item)| render_todo_row(cx, theme, &root, i, item)),
            )
    };

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(header)
        .child(body)
}

/// A single TODO row: tag badge | comment text | rel_path:line + Solve button.
fn render_todo_row(
    cx: &mut Context<EditorView>,
    theme: &crate::theme::Theme,
    root: &Path,
    _i: usize,
    item: &TodoItem,
) -> Div {
    let tag_color = match item.tag {
        TodoTag::Bug | TodoTag::Fixme => theme.error,
        TodoTag::Hack => theme.warning,
        TodoTag::Todo => theme.accent,
        TodoTag::Note => theme.fg_secondary,
    };
    let abs = root.join(&item.rel_path);
    let line = item.line;
    let col = 0usize;
    let tag = item.tag;
    let text = item.text.clone();
    let rel = item.rel_path.clone();
    let abs_row = abs.clone();

    // Clicking the row (but not the Solve button) jumps to the comment.
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .py(px(4.0))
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
                .h(px(18.0))
                .flex()
                .items_center()
                .justify_center()
                .px(px(4.0))
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(theme.accent_fg()))
                .bg(Background::from(gpui::rgb(tag_color)))
                .rounded_none()
                .child(tag.label()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(text.clone()),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(format!("{}:{}", rel, line + 1)),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                push_jump(this, &abs_row, Position { line, col });
                this.open_file_at(abs_row.clone(), line, col, mut_cx);
                mut_cx.notify();
            }),
        )
        .child(solve_button(cx, theme, abs.clone(), line, tag, text))
}

/// Right-aligned secondary "Solve with Luna" button: jumps to the comment,
/// attaches a `Sel` context pill (±15 lines), opens Luna in Controlled mode,
/// and sends "Resolve this {TAG} comment: {text}".
fn solve_button(
    cx: &mut Context<EditorView>,
    theme: &crate::theme::Theme,
    abs: PathBuf,
    line: usize,
    tag: TodoTag,
    text: String,
) -> Div {
    let tag_label = tag.label();
    let start = line.saturating_sub(15);
    let end = line + 15;
    div()
        .h(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .child("Solve with Luna")
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                // Jump to the comment line first.
                push_jump(this, &abs, Position { line, col: 0 });
                this.open_file_at(abs.clone(), line, 0, mut_cx);
                // Attach a Sel context pill (±15 lines around the comment).
                this.luna_ui.context.push(ContextPill {
                    path: abs.to_string_lossy().to_string(),
                    line_range: Some((start, end)),
                    kind: ContextPillKind::Sel,
                    pinned: false,
                });
                // Open Luna in Controlled mode and compose the resolve prompt.
                this.luna.luna_mode = LunaMode::Controlled;
                toggle_luna(this);
                this.luna_ui.chat_input = format!("Resolve this {tag_label} comment: {text}");
                send_luna_message(this, mut_cx);
            }),
        )
}
