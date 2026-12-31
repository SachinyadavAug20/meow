//! Ctrl+K inline quick-edit bar.
//! Zero decorative animations. Sharp `0px` grid throughout.
use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_engine::luna::{builtin_prompts, discover_custom};
/// Render the Ctrl+K inline quick-edit bar (empty when closed).
pub(crate) fn render_inline_edit_bar(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.inline_edit_open {
        return div();
    }
    let instruction = &view.luna_ui.inline_edit_input;
    let blink_on = view.luna_ui.composer_blink_on;
    let target = inline_edit_target(view);
    let caret = div()
        .w(px(2.0))
        .h(px(14.0))
        .flex_shrink_0()
        .rounded_none()
        .bg(if blink_on {
            gpui::Background::from(gpui::rgb(theme.accent))
        } else {
            gpui::Background::from(gpui::transparent_black())
        });
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(10.0))
        .child(
            div()
                .w(px(520.0))
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_active))
                .rounded_none()
                .p(px(SPACE_SM))
                // Header micro-row: title + target badge.
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(SPACE_XS))
                        .text_size(px(TEXT_MICRO))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .text_color(gpui::rgb(theme.fg_secondary))
                                .child("Inline Edit (Luna)"),
                        )
                        // Slash-prompt library picker button.
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .rounded_none()
                                .px(px(SPACE_XS))
                                .py(px(0.0))
                                .text_size(px(TEXT_CHROME))
                                .text_color(gpui::rgb(theme.accent_fg()))
                                .bg(if view.luna_ui.prompt_picker_open {
                                    Background::from(gpui::rgb(theme.accent))
                                } else {
                                    Background::from(gpui::rgb(theme.bg_panel))
                                })
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .child(if view.luna_ui.prompt_picker_open {
                                    "▲ Prompts"
                                } else {
                                    "/ Prompts"
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        this.luna_ui.prompt_picker_open =
                                            !this.luna_ui.prompt_picker_open;
                                        this.luna_ui.prompt_picker_selected = 0;
                                        mut_cx.notify();
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(SPACE_XS))
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child(target),
                        ),
                )
                // Input row: editable instruction text + primary Run button.
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .rounded_none()
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .child(if instruction.is_empty() {
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child(caret)
                                .child("Describe the edit for this selection…")
                        } else {
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.fg_primary))
                                .child(instruction.clone())
                                .child(caret)
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .cursor_pointer()
                                .rounded_none()
                                .px(px(SPACE_MD))
                                .py(px(SPACE_XS))
                                .text_size(px(TEXT_UI))
                                .text_color(gpui::rgb(theme.accent_fg()))
                                .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .child("Run")
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        mut_cx.stop_propagation();
                                        let instruction =
                                            this.luna_ui.inline_edit_input.trim().to_string();
                                        if !instruction.is_empty() {
                                            crate::view::view_inline_edit::submit_inline_edit(
                                                this,
                                                mut_cx,
                                                instruction,
                                            );
                                        }
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(TEXT_MICRO))
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child("Esc to close"),
                        ),
                ),
        )
        .child(render_prompt_picker(view, cx, theme))
}
/// Target badge text for the active buffer (`{name}:{line}` or `<buffer>`).
fn inline_edit_target(view: &EditorView) -> String {
    let active_buf = view.session.workspace.active_buffer();
    let name = active_buf
        .and_then(|b| b.path.as_ref())
        .and_then(|p| p.file_name().and_then(|n| n.to_str()))
        .unwrap_or("<buffer>");
    let range = if let Some((start, end)) = view.session.vim.visual_range {
        format!(":{}-{}", start + 1, end + 1)
    } else {
        let line = active_buf.map(|b| b.cursor.line).unwrap_or(0);
        format!(":{}", line.saturating_add(1))
    };
    format!("{name}{range}")
}
/// Render the slash-prompt picker dropdown (empty when closed).
pub(crate) fn render_prompt_picker(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.prompt_picker_open {
        return div();
    }
    let root = view.session.workspace.root_dir.clone().unwrap_or_default();
    let mut items: Vec<(String, String)> = builtin_prompts()
        .iter()
        .map(|p| (p.label.to_string(), p.template.to_string()))
        .collect();
    for custom in discover_custom(&root) {
        items.push((custom.label.clone(), custom.body.clone()));
    }
    let selected = view
        .luna_ui
        .prompt_picker_selected
        .min(items.len().saturating_sub(1));
    let rows: Vec<Div> = items
        .iter()
        .enumerate()
        .map(|(i, (label, body))| {
            let row_selected = i == selected;
            let label = label.clone();
            let body = body.clone();
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .text_size(px(TEXT_CHROME))
                .text_color(if row_selected {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.fg_primary)
                })
                .bg(if row_selected {
                    Background::from(gpui::rgb(theme.accent))
                } else {
                    Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(label)
                .child(" · ")
                .child(truncate_preview(&body, 38));
            row = row.on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, mut_cx| {
                    let active_file = this
                        .session
                        .workspace
                        .active_buffer()
                        .and_then(|b| b.path.as_ref())
                        .and_then(|p| p.to_str())
                        .map(|s| s.to_string())
                        .unwrap_or_default();
                    let rendered = body.replace("{args}", "").replace("{file}", &active_file);
                    this.luna_ui.inline_edit_input = rendered;
                    this.luna_ui.prompt_picker_open = false;
                    mut_cx.notify();
                }),
            );
            row
        })
        .collect();
    div()
        .absolute()
        .top(px(78.0))
        .left(px(0.0))
        .right(px(0.0))
        .flex()
        .flex_col()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_active))
        .rounded_none()
        .children(rows)
}
/// Truncate a string to at most `max` characters for a short preview.
fn truncate_preview(s: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, c) in s.char_indices() {
        if i >= max {
            break;
        }
        out.push(c);
    }
    if s.chars().count() > max {
        out.push('\u{2026}');
    }
    out
}
