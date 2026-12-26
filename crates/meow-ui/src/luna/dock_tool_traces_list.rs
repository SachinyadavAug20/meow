//! Expanded tool-call trace list.
//!
//! Sharp `0px` grid throughout.

use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{
    Background, Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled, div, px,
};

/// Expanded list of individual tool-call rows (compact, clickable to inspect).
pub(crate) fn render_expanded_list(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let traces = &view.luna.tool_traces;
    let mut children: Vec<Div> = traces
        .iter()
        .enumerate()
        .flat_map(|(i, entry)| {
            let ok = entry.ok;
            let in_flight = !ok && entry.output_preview.is_empty();
            let status_pill = div()
                .px(px(SPACE_XS))
                .py(px(0.0))
                .h(px(16.0))
                .bg(if in_flight {
                    Background::from(gpui::rgb(theme.accent))
                } else if ok {
                    Background::from(gpui::rgb(theme.success))
                } else {
                    Background::from(gpui::rgb(theme.error))
                })
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.accent_fg()))
                .child(if in_flight {
                    "RUN"
                } else if ok {
                    "OK"
                } else {
                    "ERR"
                });
            let row = div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(8.0))
                .py(px(4.0))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .flex_shrink_0()
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .text_size(px(TEXT_MICRO))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(SharedString::from(entry.tool.clone()))
                        .child(SharedString::from(entry.summary.clone())),
                )
                .child(status_pill)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        if this.luna_ui.expanded_traces.contains(&i) {
                            this.luna_ui.expanded_traces.remove(&i);
                        } else {
                            this.luna_ui.expanded_traces.insert(i);
                        }
                        mut_cx.notify();
                    }),
                );
            let mut entry_children: Vec<Div> = vec![row];
            if view.luna_ui.expanded_traces.contains(&i) {
                entry_children.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .bg(Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .overflow_hidden()
                        .text_size(px(10.0))
                        .line_height(px(16.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(format!(
                            "args: {}",
                            truncate_trace_preview(&entry.arguments, 160)
                        ))
                        .child(if entry.output_preview.is_empty() {
                            "output: (pending)".to_string()
                        } else {
                            format!(
                                "output: {}",
                                truncate_trace_preview(&entry.output_preview, 240)
                            )
                        }),
                );
            }
            entry_children
        })
        .collect();

    // Collapse toggle at the bottom.
    children.push(
        div()
            .flex()
            .items_center()
            .gap(px(SPACE_XS))
            .px(px(SPACE_SM))
            .py(px(SPACE_XS))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_muted))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    mut_cx.stop_propagation();
                    this.luna_ui.traces_expanded = false;
                    mut_cx.notify();
                }),
            )
            .child("✕ Collapse"),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .children(children)
}

fn truncate_trace_preview(s: &str, max_chars: usize) -> String {
    let single_line: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = single_line.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}
