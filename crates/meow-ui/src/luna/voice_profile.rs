//! Voice Profile card for the Human tab.
//!
//! Shows the indexed vault path, builds/refreshes the voice skill, and offers
//! to edit `human-voice.md` directly.
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};
use std::env;
use std::path::{Path, PathBuf};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{
    ChunkKind, chunk, compute_stylometrics, embed, generate_voice_skill, ingest_folder,
};

/// Render the voice profile card.
pub(crate) fn render_voice_profile(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    let skill_empty = view.luna_ui.human_voice_skill.is_empty();
    let home = env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".config/meow/skills/human-voice.md"))
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let home_for_edit = home.clone();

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
                .child("Voice profile")
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(if skill_empty {
                            "Not built yet"
                        } else {
                            "Built"
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .text_size(px(10.5))
                .text_color(gpui::rgb(theme.foreground))
                .child(if skill_empty {
                    "No voice skill yet. Add your Obsidian vault or notes folder, then build the skill."
                        .to_string()
                } else {
                    view.luna_ui.human_voice_skill.clone()
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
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
                        .child("Build / Refresh Voice Skill")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                let folder = PathBuf::from(".");
                                let entries = ingest_folder(&folder);
                                let style = compute_stylometrics(&entries);
                                let excerpts: Vec<&str> = entries
                                    .iter()
                                    .take(3)
                                    .map(|e| e.content.as_str())
                                    .collect();
                                this.luna_ui.human_voice_skill =
                                    generate_voice_skill(&style, &excerpts);
                                // Index the ingested notes into the local RAG index.
                                for entry in &entries {
                                    for c in chunk(
                                        Path::new(&entry.path),
                                        &entry.content,
                                        ChunkKind::Markdown,
                                    ) {
                                        let vector = embed(&c.content, 64);
                                        this.luna_ui.rag_index.add(&c, Some(vector));
                                        this.luna_ui.rag_chunks
                                            .insert(c.id.clone(), c.content.clone());
                                    }
                                }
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
                        .child("Edit human-voice.md")
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                if !home_for_edit.is_empty() {
                                    this.open_file(
                                        PathBuf::from(&home_for_edit),
                                        mut_cx,
                                    );
                                }
                                mut_cx.notify();
                            }),
                        ),
                ),
        )
}

/// `1px theme.border_strong` divider between panel sections.
pub(crate) fn render_divider(theme: &Theme) -> Div {
    div()
        .h(px(1.0))
        .w_full()
        .bg(gpui::Background::from(gpui::rgb(theme.border_strong)))
}
