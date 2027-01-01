//! Tasks dropdown for the Command Runner drawer.
//!
//! Renders the "Tasks" header button and the list of auto-discovered project
//! tasks (Cargo.toml / package.json / Makefile / pyproject.toml) that fill the
//! runner input when selected.

use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful, Styled,
    div, px,
};
use meow_engine::tasks::discover_tasks;

/// Tasks dropdown button in the runner header. Opens/closes the list of
/// auto-discovered project tasks and fills the runner input on selection.
pub(crate) fn tasks_button(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Div {
    let label = if view.runner.tasks_open {
        "Tasks \u{25b2}"
    } else {
        "Tasks \u{25bc}"
    };
    div()
        .h(px(20.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(SPACE_MD))
        .text_size(px(TEXT_CHROME))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(if view.runner.tasks_open {
            theme.accent
        } else {
            theme.bg_elevated
        })))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .cursor_pointer()
        .child(label)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                if !this.runner.tasks_open {
                    // Populate discovered tasks on open.
                    let root = this.session.workspace.root_dir.clone().unwrap_or_default();
                    this.runner.tasks = discover_tasks(&root);
                    this.runner.tasks_selected = 0;
                }
                this.runner.tasks_open = !this.runner.tasks_open;
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        )
}

/// Render the auto-discovered project tasks as a list of clickable rows that
/// fill the runner input when selected.
pub(crate) fn render_runner_tasks_dropdown(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
) -> Stateful<Div> {
    let mut rows: Vec<_> = Vec::new();
    for (i, task) in view.runner.tasks.iter().enumerate() {
        let selected = view.runner.tasks_selected == i;
        let mut row = div()
            .h(px(20.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .text_size(px(TEXT_CHROME))
            .text_color(if selected {
                gpui::rgb(theme.accent_fg())
            } else {
                gpui::rgb(theme.fg_primary)
            })
            .bg(if selected {
                Background::from(gpui::rgb(theme.accent))
            } else {
                Background::from(gpui::rgb(theme.bg_panel))
            })
            .border_b_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .cursor_pointer()
            .child(task.name.clone())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(task.source.clone()),
            );
        let command = task.command.clone();
        row = row.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |view, _, _, mut_cx| {
                view.runner.set_active_input(command.clone());
                view.runner.tasks_open = false;
                view.focus_stack
                    .focus_pane(crate::focus_stack::UiLayer::CommandRunner);
                mut_cx.stop_propagation();
                mut_cx.notify();
            }),
        );
        if selected {
            row = row.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .w(px(2.0))
                    .bg(Background::from(gpui::rgb(theme.accent))),
            );
        }
        rows.push(row);
    }
    div()
        .id("runner-tasks-dropdown")
        .flex()
        .flex_col()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_strong))
        .children(rows)
}
