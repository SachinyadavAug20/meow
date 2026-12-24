//! Luna composer rendering: context pills, input display, Send/Stop.
//!
//! All `0px` corners (`rounded_none`). Input handling and wake-driven
//! streaming live in `composer_input.rs`.

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::luna::composer_send_stop::render_send_stop_button;
use crate::{
    icons::close_icon, luna::composer_context::pill_label_relative, theme::Theme, tokens::*,
    view::EditorView,
};
use meow_core::breadcrumbs;
use meow_core::luna::{ContextPill, ContextPillKind};

/// Render the composer strip (context pills + toolbar + input + Send/Stop).
pub(crate) fn render_luna_composer(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let sending = view.luna.streaming;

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
        .child(render_context_pills(view, cx, theme))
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
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.foreground))
                .px(px(SPACE_MD))
                .py(px(SPACE_SM))
                .child(if view.luna_ui.chat_input.is_empty() {
                    div()
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("Ask luna about your code…")
                } else {
                    div().child(view.luna_ui.chat_input.clone())
                }),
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

/// Context pills above the input, each with a remove button. Clicking a pill
/// body toggles its `pinned` state (pinned pills survive `send_luna_message`);
/// clicking `×` removes it. Pinned pills show a `theme.accent` 1px border and
/// a subtle pin glyph.
fn render_context_pills(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if view.luna_ui.context.is_empty() {
        return div();
    }
    div().flex().flex_wrap().gap(px(SPACE_XS)).children(
        view.luna_ui.context.iter().enumerate().map(|(i, pill)| {
            let pinned = pill.pinned;
            let label = pill_label_relative(view, pill);
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border(if pinned { px(1.0) } else { px(0.0) })
                .border_color(if pinned {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        // Guard against index shift if a sibling pill was just removed.
                        if let Some(pill) = this.luna_ui.context.get_mut(i) {
                            pill.pinned = !pill.pinned;
                        }
                        mut_cx.notify();
                    }),
                )
                .child(label)
                .child(if pinned {
                    div()
                        .w(px(10.0))
                        .h(px(10.0))
                        .flex_shrink_0()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.accent))
                        .child("●")
                } else {
                    div()
                })
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .child(close_icon(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                if i < this.luna_ui.context.len() {
                                    this.luna_ui.context.remove(i);
                                }
                                cx.notify();
                            }),
                        ),
                )
        }),
    )
}
