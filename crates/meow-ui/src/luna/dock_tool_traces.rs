//! Expandable tool-call trace rows for the Luna chat stream.
//!
//! Each row shows a compact status line (tool + summary). Clicking a row
//! expands a `0px` monospace preview of the tool's arguments and output
//! summary, toggled via [`crate::luna::state::LunaUiState::expanded_traces`].

use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled, div, px};

/// Render the inline tool-execution traces, with per-row expand/collapse.
/// `trace_offset` is the index of the first displayed trace within the full
/// `tool_traces` vector (used to keep `expanded_traces` indices stable).
pub(crate) fn render_tool_traces(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    trace_offset: usize,
) -> Div {
    if view.luna.tool_traces.is_empty() {
        return div();
    }
    const MAX_TRACES: usize = 8;
    let traces = &view.luna.tool_traces;
    let (display_traces, earlier_count) = if traces.len() > MAX_TRACES {
        (
            &traces[traces.len() - MAX_TRACES..],
            traces.len() - MAX_TRACES,
        )
    } else {
        (traces.as_slice(), 0)
    };

    let mut children: Vec<Div> = display_traces
        .iter()
        .enumerate()
        .flat_map(|(trace_idx, entry)| {
            let global_idx = trace_offset + trace_idx;
            let expanded = view.luna_ui.expanded_traces.contains(&global_idx);
            let ok = entry.ok;
            let in_flight = entry.output_preview.is_empty() && !ok;

            let tool_div = div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(SharedString::from(entry.tool.clone()));
            let summary_div = div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(SharedString::from(entry.summary.clone()));
            let left = div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .child(tool_div)
                .child(summary_div);
            let status_pill = div()
                .px(px(SPACE_XS))
                .py(px(0.0))
                .h(px(16.0))
                .bg(if in_flight {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else if ok {
                    gpui::Background::from(gpui::rgb(theme.success))
                } else {
                    gpui::Background::from(gpui::rgb(theme.error))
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
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .flex_shrink_0()
                .w_full()
                .child(left)
                .child(status_pill)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        if expanded {
                            this.luna_ui.expanded_traces.remove(&global_idx);
                        } else {
                            this.luna_ui.expanded_traces.insert(global_idx);
                        }
                        mut_cx.notify();
                    }),
                );

            let mut entry_children: Vec<Div> = vec![row];
            if expanded {
                entry_children.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .text_size(px(10.0))
                        .line_height(px(16.0))
                        .font_family(theme.code_font.clone())
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(format!("args: {}", entry.arguments))
                        .child(if entry.output_preview.is_empty() {
                            "output: (pending)".to_string()
                        } else {
                            format!("output: {}", entry.output_preview)
                        }),
                );
            }
            entry_children
        })
        .collect();

    if earlier_count > 0 {
        children.push(
            div()
                .px(px(SPACE_LG))
                .py(px(4.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(format!("+{earlier_count} earlier tool calls")),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .children(children)
}
