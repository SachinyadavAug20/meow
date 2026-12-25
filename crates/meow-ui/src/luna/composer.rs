//! Luna composer rendering: context pills, input display, Send/Stop.
//!
//! All `0px` corners (`rounded_none`). Input handling and wake-driven
//! streaming live in `composer_input.rs`.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::luna::composer_send_stop::render_send_stop_button;
use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_core::breadcrumbs;
use meow_core::luna::{ContextPill, ContextPillKind};

/// Render the composer strip (context pills, toolbar, input + Send/Stop).
pub(crate) fn render_luna_composer(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let sending = view.luna.streaming;
    let focused = view.luna_ui.composer_focused;
    let blink_on = focused && view.luna_ui.composer_blink_on;

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_SM))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .rounded_none()
        .child(crate::luna::composer_pills::render_context_pills(
            view, cx, theme,
        ))
        .child(render_context_toolbar(view, cx, theme))
        .child(
            // Input display: shows `luna_input`.
            div()
                .id("luna-composer")
                .cursor_pointer()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .min_h(px(60.0))
                .max_h(px(180.0))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(if focused {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.foreground))
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        if !this.luna_ui.composer_focused {
                            this.luna_ui.composer_focused = true;
                            this.reset_composer_blink(mut_cx);
                        }
                        mut_cx.notify();
                    }),
                )
                .child(render_composer_input(view, focused, blink_on, theme)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .child(render_send_stop_button(cx, theme, sending))
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if sending {
                            "Stop generation"
                        } else {
                            "Enter send · Shift+Enter newline · Esc close"
                        }),
                ),
        )
}

/// Render the composer input text with an optional blinking caret.
///
/// When empty AND focused: shows a blinking 2px×14px caret to the left of the
/// muted placeholder so the insertion point is unmistakable even before the
/// first character is typed.
/// When non-empty: shows the text plus a blinking caret after the last
/// character on the final line (invisible placeholder when blink is off so
/// layout never jitters).
fn render_composer_input(view: &EditorView, focused: bool, blink_on: bool, theme: &Theme) -> Div {
    let is_luna_focused = focused;
    if view.luna_ui.chat_input.is_empty() {
        return div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .child(if is_luna_focused {
                // Blinking caret before the placeholder when empty + focused.
                div()
                    .w(px(2.0))
                    .h(px(14.0))
                    .flex_shrink_0()
                    .rounded_none()
                    .bg(if blink_on {
                        gpui::Background::from(gpui::rgb(theme.accent))
                    } else {
                        gpui::Background::from(gpui::rgb(theme.bg_panel))
                    })
            } else {
                div()
            })
            .child(
                div()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("Ask luna about your code…"),
            );
    }
    // Non-empty: show text lines, with a blinking caret after the last char.
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .children(
            view.luna_ui
                .chat_input
                .lines()
                .enumerate()
                .map(|(i, line)| {
                    let is_last = i == view.luna_ui.chat_input.lines().count() - 1;
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(div().child(line.to_string()))
                        .child(if is_last && is_luna_focused {
                            // Blinking caret after the last character.
                            div()
                                .w(px(2.0))
                                .h(px(14.0))
                                .flex_shrink_0()
                                .rounded_none()
                                .bg(if blink_on {
                                    gpui::Background::from(gpui::rgb(theme.accent))
                                } else {
                                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                                })
                        } else {
                            div()
                        })
                }),
        )
}

/// Context toolbar: crisp `0px` secondary micro-buttons to attach the active
/// buffer as a File / Sel / Diag context pill.
fn render_context_toolbar(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let has_buffer = view
        .session
        .workspace
        .active_buffer()
        .and_then(|b| b.path.clone())
        .is_some();

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .child(context_micro_button(
            cx,
            "+ File",
            ContextPillKind::File,
            theme,
            has_buffer,
        ))
        .child(context_micro_button(
            cx,
            "+ Sel",
            ContextPillKind::Sel,
            theme,
            has_buffer,
        ))
        .child(context_micro_button(
            cx,
            "+ Diag",
            ContextPillKind::Diag,
            theme,
            has_buffer,
        ))
        .child(context_micro_button(
            cx,
            "+ Sym",
            ContextPillKind::Sym,
            theme,
            has_buffer,
        ))
        .child(crate::luna::composer_rules::render_rules_badge(
            view, cx, theme,
        ))
}

/// One context-pill micro-button: `theme.fg_primary` on `theme.bg_elevated`
/// with a `1px theme.border_subtle` hairline, `0px` corners.
fn context_micro_button(
    cx: &mut gpui::Context<EditorView>,
    label: &'static str,
    kind: ContextPillKind,
    theme: &Theme,
    enabled: bool,
) -> Div {
    let mut btn = div()
        .flex()
        .items_center()
        .justify_center()
        .px(px(8.0))
        .py(px(2.0))
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(if enabled {
            gpui::rgb(theme.fg_primary)
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .bg(if enabled {
            gpui::Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(label);

    if enabled {
        btn = btn.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                let Some(buf) = this.session.workspace.active_buffer() else {
                    return;
                };
                if kind == ContextPillKind::Sym {
                    let cursor_line = buf.cursor_position().line;
                    let text: String = (0..buf.line_count())
                        .filter_map(|l| buf.line_str(l))
                        .collect::<Vec<_>>()
                        .join("\n");
                    if let Some(sym) =
                        breadcrumbs::find_enclosing_symbol(&text, buf.language, cursor_line)
                    {
                        this.luna_ui.context.push(ContextPill {
                            path: sym.name,
                            line_range: Some((sym.start_line, sym.end_line)),
                            kind: ContextPillKind::Sym,
                            pinned: false,
                        });
                        mut_cx.notify();
                    } else {
                        this.session
                            .workspace
                            .set_status("No enclosing symbol at cursor".to_string());
                        mut_cx.notify();
                    }
                    return;
                }
                let Some(path) = buf.path.clone() else {
                    return;
                };
                this.luna_ui.context.push(ContextPill {
                    path: path.to_string_lossy().to_string(),
                    line_range: None,
                    kind,
                    pinned: false,
                });
                mut_cx.notify();
            }),
        );
    }
    btn
}
