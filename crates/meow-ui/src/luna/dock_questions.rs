//! Question Gate Card: rendered inside the Luna dock while the control machine
//! is in the `Clarifying` phase. Each question is a crisp `0px` card with
//! clickable option chips plus an optional custom text input, and a
//! `Confirm Answers` button.
//!
//! The LLM may never skip straight to code edits: execution stays gated until
//! every required question is answered (enforced by [`ControlMachine`]).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{AgentPhase, ClarifyingQuestion};

/// Render the question gate card. Returns an empty div unless the control
/// machine is in the `Clarifying` phase.
pub(crate) fn render_luna_questions(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let control = &view.luna.control;
    if control.phase != AgentPhase::Clarifying || control.questions.is_empty() {
        return div();
    }

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_MD))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.foreground))
                .child("Clarifying questions"),
        )
        .children(
            control
                .questions
                .iter()
                .enumerate()
                .map(|(i, q)| render_question_card(cx, theme, view, i, q)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_MD))
                .pt(px(SPACE_MD))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(12.0))
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .child("Confirm answers")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                // Answers are stored in `luna_ui.answers` as
                                // the user interacts; confirming advances the
                                // phase to Planning via the control machine.
                                if let Err(e) = this.luna.control.submit_for_approval() {
                                    this.luna.error = Some(e.to_string());
                                }
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
}

/// One question card: prompt + option chips + optional custom input.
fn render_question_card(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
    _index: usize,
    q: &ClarifyingQuestion,
) -> Div {
    let answered = view
        .luna_ui
        .answers
        .get(&q.id)
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    let custom_focused = view.luna_ui.custom_qid.as_deref() == Some(&q.id);

    let _ = _index;
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_SM))
        .px(px(SPACE_MD))
        .py(px(SPACE_MD))
        .bg(if custom_focused {
            gpui::Background::from(gpui::rgb(theme.bg_elevated))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(if custom_focused {
            gpui::rgb(theme.accent)
        } else {
            gpui::rgb(theme.border_subtle)
        })
        .rounded_none()
        .text_size(px(12.0))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(if q.required { "Required" } else { "Optional" }),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(gpui::rgb(theme.foreground))
                .child(q.prompt.clone()),
        )
        .child(
            div().flex().flex_wrap().gap(px(SPACE_XS)).children(
                q.options
                    .iter()
                    .enumerate()
                    .map(|(opt_idx, opt)| render_option_chip(cx, theme, view, opt_idx, opt, q)),
            ),
        )
        .child(if q.allow_custom {
            render_custom_input(cx, theme, view, q, custom_focused)
        } else {
            div()
        })
        .child(if answered {
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.success))
                .child("Answered")
        } else {
            div()
        })
}

/// One option chip: clicking records the answer and clears custom focus.
fn render_option_chip(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
    _option_index: usize,
    option: &str,
    q: &ClarifyingQuestion,
) -> Div {
    let selected = view.luna_ui.answers.get(&q.id) == Some(&option.to_string());
    // Clone into owned values so the click listener can outlive this call.
    let option_owned = option.to_string();
    let qid = q.id.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .text_size(px(12.0))
        .text_color(if selected {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if selected {
            gpui::Background::from(gpui::rgb(theme.accent))
        } else {
            gpui::Background::from(gpui::rgb(theme.bg_panel))
        })
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(option_owned.clone())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                this.luna_ui
                    .answers
                    .insert(qid.clone(), option_owned.clone());
                this.luna_ui.custom_qid = None;
                mut_cx.notify();
            }),
        )
}

/// Custom freeform text input: click to focus, then type (routed in
/// `view_input.rs`).
fn render_custom_input(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    view: &EditorView,
    q: &ClarifyingQuestion,
    focused: bool,
) -> Div {
    let current = view.luna_ui.answers.get(&q.id).cloned().unwrap_or_default();
    let placeholder = if current.is_empty() {
        "Type your answer…".to_string()
    } else {
        current
    };
    // Clone into an owned value so the click listener can outlive this call.
    let qid = q.id.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .pt(px(SPACE_XS))
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("Or type your own answer"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .cursor_pointer()
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(if focused {
                    gpui::Background::from(gpui::rgb(theme.bg_elevated))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(if focused {
                    gpui::rgb(theme.accent)
                } else {
                    gpui::rgb(theme.border_subtle)
                })
                .rounded_none()
                .text_size(px(12.0))
                .text_color(gpui::rgb(theme.foreground))
                .child(placeholder)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.custom_qid = Some(qid.clone());
                        mut_cx.notify();
                    }),
                ),
        )
}
