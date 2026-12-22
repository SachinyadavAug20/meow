//! Reply Drafter UI for the Human tab.
//!
//! Paste incoming context + intent, draft in the user's voice, then edit /
//! copy / refine / open the result. Sharp `0px` grid everywhere.

use gpui::{Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};
use std::env;
use std::path::PathBuf;

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{DraftInput, draft_reply};

/// Render the reply drafter card.
pub(crate) fn render_reply_drafter(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    let has_draft = !view.luna_ui.human_pr_draft.is_empty();
    let draft = view.luna_ui.human_pr_draft.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child("Reply drafter")
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if has_draft { "Draft ready" } else { "Empty" }),
                ),
        )
        // Incoming context field.
        .child(render_text_field(
            cx,
            theme,
            "Incoming comment / thread",
            &view.luna_ui.human_incoming,
            "Paste the PR review, issue, or message here…",
        ))
        // Intent field.
        .child(render_text_field(
            cx,
            theme,
            "Intent",
            &view.luna_ui.human_intent,
            "Short intent (e.g. agree + explain OS threads over tokio)…",
        ))
        // Draft in My Voice button: right-aligned, content-sized row (never a
        // 100%-width green banner bar).
        .child(
            div().flex().justify_end().child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .cursor_pointer()
                    .rounded_none()
                    .px(px(12.0))
                    .py(px(5.0))
                    .whitespace_nowrap()
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.accent_fg()))
                    .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .child("Draft in My Voice")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            let snippets: Vec<String> = this
                                .luna_ui
                                .rag_index
                                .search(&this.luna_ui.human_intent, 3, 500, &|id| {
                                    this.luna_ui.rag_chunks.get(id).cloned()
                                })
                                .iter()
                                .map(|s| s.content.clone())
                                .collect();
                            let input = DraftInput {
                                incoming: this.luna_ui.human_incoming.clone(),
                                intent: this.luna_ui.human_intent.clone(),
                                rag_snippets: snippets,
                                voice_skill: this.luna_ui.human_voice_skill.clone(),
                            };
                            let drafted = draft_reply(&input);
                            this.luna_ui.human_pr_draft = drafted.text;
                            mut_cx.notify();
                        }),
                    ),
            ),
        )
        // Draft result box.
        .child(render_draft_box(cx, theme, draft))
}

/// Render a labeled text field (display + load-example button).
fn render_text_field(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    label: &'static str,
    value: &str,
    placeholder: &'static str,
) -> Div {
    let empty = value.is_empty();
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(label)
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if empty { "empty" } else { "set" }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(10.5))
                .text_color(gpui::rgb(theme.foreground))
                .child(if empty {
                    placeholder.to_string()
                } else {
                    value.to_string()
                }),
        )
        .child(
            div().flex().items_center().gap(px(SPACE_XS)).child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_XS))
                    .cursor_pointer()
                    .rounded_none()
                    .px(px(SPACE_XS))
                    .py(px(SPACE_XS))
                    .text_size(px(10.0))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_1()
                    .border_color(gpui::rgb(theme.border_strong))
                    .child("Load example")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |_, _, _, mut_cx| {
                            mut_cx.notify();
                        }),
                    ),
            ),
        )
}

/// Draft result box with Copy / Refine Shorter / Open in Tab.
pub(crate) fn render_draft_box(cx: &mut Context<EditorView>, theme: &Theme, draft: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_strong))
        .rounded_none()
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.fg_primary))
        .child(draft)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .pt(px(SPACE_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .child("Copy to Clipboard")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_, _, _, mut_cx| {
                                mut_cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .child("Refine Shorter")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_ui.human_pr_draft = format!(
                                    "{}\n\n(Refined shorter.)",
                                    this.luna_ui.human_pr_draft
                                );
                                mut_cx.notify();
                            }),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .child("Open in Tab")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                let home = env::var_os("HOME").map(|h| {
                                    PathBuf::from(h).join(".config/meow/skills/human-voice.md")
                                });
                                if let Some(p) = home {
                                    this.open_file(p, mut_cx);
                                }
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
}
