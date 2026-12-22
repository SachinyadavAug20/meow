//! Prompt Proxy UI for the Luna dock.
//!
//! Shows a Prompt Proxy bar above the composer: `Attach Image` button,
//! `Prompt Proxy` button, and an inline editable Compiled Prompt Review box.
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{
    icons::close_icon, luna::composer_input::send_luna_message,
    luna::proxy_panel_chips::render_attached_chips, theme::Theme, tokens::*, view::EditorView,
};
use meow_engine::luna::{ProxyBundle, compile};

/// Render the Prompt Proxy bar above the composer.
pub(crate) fn render_proxy_bar(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .py(px(SPACE_XS))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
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
                .child("Prompt Proxy")
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.accent))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("Attach Image")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |_this, _, _, mut_cx| {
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
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .child("Prompt Proxy")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                let bundle = ProxyBundle::new(this.luna_ui.proxy_input.clone());
                                let profile =
                                    this.luna.config.profile().cloned().unwrap_or_default();
                                if let Ok(mut compiled) = compile(
                                    &bundle,
                                    profile.base_url(),
                                    profile.model.as_str(),
                                    profile.api_key().as_deref().unwrap_or(""),
                                ) {
                                    if !this.luna_ui.rag_chunks.is_empty() {
                                        let snippets = this.luna_ui.rag_index.search(
                                            &this.luna_ui.proxy_input,
                                            3,
                                            600,
                                            &|id| this.luna_ui.rag_chunks.get(id).cloned(),
                                        );
                                        if !snippets.is_empty() {
                                            let mut ctx =
                                                "\n\n## Relevant Workspace Context\n".to_string();
                                            for s in snippets {
                                                ctx.push_str(&format!("- {}\n", s.content));
                                            }
                                            compiled.text.push_str(
                                                &ctx.chars().take(2000).collect::<String>(),
                                            );
                                        }
                                    }
                                    this.luna_ui.compiled_prompt = Some(compiled);
                                    this.luna_ui.proxy_open = true;
                                }
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        .child(render_attached_chips(view, cx, theme))
        .child(render_proxy_review(view, cx, theme))
}

/// Render the compiled prompt review panel (editable, with Send/Discard).
fn render_proxy_review(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if !view.luna_ui.proxy_open {
        return div();
    }
    let compiled = view.luna_ui.compiled_prompt.clone().unwrap_or_default();
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_LG))
        .py(px(SPACE_MD))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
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
                .child("Compiled prompt (review before sending)")
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_XS))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .child("edit"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.foreground))
                .child(compiled.text),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .child(format!(
                    "skills: {} | files: {} | images: {} | est. tokens: {}",
                    compiled.attached_skills.len(),
                    compiled.included_files.len(),
                    compiled.included_images,
                    compiled.estimated_tokens
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .pt(px(SPACE_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .child("Send to Luna")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                if let Some(c) = &this.luna_ui.compiled_prompt {
                                    this.luna_ui.chat_input = c.text.clone();
                                }
                                this.luna_ui.proxy_open = false;
                                this.luna_ui.compiled_prompt = None;
                                send_luna_message(this, mut_cx);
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
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .child("Edit in Composer")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                if let Some(c) = &this.luna_ui.compiled_prompt {
                                    this.luna_ui.chat_input = c.text.clone();
                                }
                                this.luna_ui.proxy_open = false;
                                this.luna_ui.compiled_prompt = None;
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
                        .px(px(SPACE_MD))
                        .py(px(SPACE_XS))
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                        .child("Discard")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                this.luna_ui.proxy_open = false;
                                this.luna_ui.compiled_prompt = None;
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_MD))
                .py(px(SPACE_XS))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .child(close_icon(10.0))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.proxy_open = false;
                        this.luna_ui.compiled_prompt = None;
                        mut_cx.notify();
                    }),
                ),
        )
}
