use crate::theme::Theme;
use crate::view::EditorView;
/// Bottom console/tasks drawer panel.
///
/// Rendered below the main editor panel when `bottom_panel_open` is true.
/// Shows two tabs: `Console` (live command output) and `Tasks` (quick-run
/// pills from `.meow/tasks.toml`). Styled as a clean terminal card.
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    Window, div, px,
};
use meow_core::config::Task;

/// Height of the bottom panel.
pub const BOTTOM_PANEL_H: f32 = 200.0;

/// Toggle the bottom panel open/closed.
pub(crate) fn toggle_bottom_panel(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.bottom_panel_open = !view.bottom_panel_open;
    cx.notify();
}

/// Render the bottom panel drawer.
///
/// Two tabs: `Console` (task output / system log) and `Tasks` (quick-run
/// pills). Styled as a minimal terminal card with a hairline top border,
/// subtle hover states, and `Clear` / `Close` actions.
pub(crate) fn render_bottom_panel(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    _window: &mut Window,
) -> Div {
    if !view.bottom_panel_open {
        return div();
    }

    let tasks = &view.tasks;

    div()
        .h(px(BOTTOM_PANEL_H))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .min_h_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            // Tab strip: Console | Tasks
            div()
                .h(px(32.0))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .flex()
                .items_center()
                .px(px(10.0))
                .gap(px(6.0))
                .child(bottom_panel_tab(
                    cx,
                    theme,
                    "bottom-tab-console",
                    "Console",
                    true,
                    |_, _| {},
                ))
                .child(bottom_panel_tab(
                    cx,
                    theme,
                    "bottom-tab-tasks",
                    "Tasks",
                    false,
                    |_, _| {},
                ))
                .child(div().flex_1())
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(gpui::px(4.0))
                        .text_xs()
                        .text_color(gpui::rgb(theme.accent))
                        .cursor_pointer()
                        .child("Close")
                        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.bottom_panel_open = false;
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                ),
        )
        .child(
            // Panel body: task pills + output area.
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .px(px(10.0))
                .py(px(10.0))
                .gap(px(10.0))
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .child(
                    // Tasks quick-run pills.
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .children(tasks.iter().enumerate().map(|(i, task)| {
                            bottom_panel_task_pill(
                                cx,
                                theme,
                                format!("bottom-task-{i}").as_str(),
                                task,
                            )
                        })),
                )
                .child(
                    // Output area (read-only log).
                    div()
                        .flex_1()
                        .min_h_0()
                        .bg(Background::from(gpui::rgb(0x0f0f0f)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded(gpui::px(6.0))
                        .overflow_hidden()
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(6.0))
                                .text_xs()
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .child("No task output yet."),
                        ),
                ),
        )
        .child(
            // Footer: status badge + Clear / Close actions.
            div()
                .h(px(30.0))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_t_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .flex()
                .items_center()
                .px(px(10.0))
                .gap(px(10.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Idle"),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(gpui::px(4.0))
                        .text_xs()
                        .text_color(gpui::rgb(theme.accent))
                        .cursor_pointer()
                        .child("Clear")
                        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover)))),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(gpui::px(4.0))
                        .text_xs()
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .cursor_pointer()
                        .child("Close")
                        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.bottom_panel_open = false;
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        ),
                ),
        )
}

fn bottom_panel_tab<F>(
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    _id: &'static str,
    label: &str,
    active: bool,
    _on_click: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    if active {
        div()
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(gpui::rgb(theme.accent))
            .cursor_pointer()
            .px(px(10.0))
            .py(px(2.0))
            .rounded(gpui::px(4.0))
            .bg(Background::from(gpui::rgb(theme.accent)))
            .text_color(gpui::rgb(if theme.background > 0xffffff / 2 {
                0x11111b
            } else {
                0xffffff
            }))
            .child(label.to_string())
    } else {
        div()
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(gpui::rgb(theme.fg_secondary))
            .cursor_pointer()
            .px(px(10.0))
            .py(px(2.0))
            .rounded(gpui::px(4.0))
            .child(label.to_string())
    }
}

fn bottom_panel_task_pill(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    _id: &str,
    task: &Task,
) -> Div {
    let task_name = task.name.clone();
    let mut btn = div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .px(px(10.0))
        .py(px(4.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(6.0))
        .cursor_pointer()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_primary))
        .child(format!("▶ {}", task.name))
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));

    btn.interactivity().on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, _, cx| {
            this.execute_task(&task_name, cx);
            cx.stop_propagation();
            cx.notify();
        }),
    );
    btn
}
