//! Marketplace panel: built-in catalog + Pull Marketplace + install rows.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{CatalogEntry, Marketplace};

/// Render the marketplace panel: search results + Pull Marketplace + catalog.
pub(crate) fn render_marketplace_panel(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let q = view.luna_ui.skills_search.to_lowercase();

    // Built-in catalog (always available offline).
    let builtin: Vec<CatalogEntry> = builtin_catalog();

    let filtered: Vec<&CatalogEntry> = builtin
        .iter()
        .filter(|e| {
            q.is_empty()
                || e.name.to_lowercase().contains(&q)
                || e.description.to_lowercase().contains(&q)
        })
        .collect();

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
                .child("Marketplace")
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(9.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("search · pull · install"),
                ),
        )
        .children(
            filtered
                .iter()
                .map(|e| render_marketplace_row(cx, theme, e)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(SPACE_XS))
                .px(px(SPACE_SM))
                .py(px(SPACE_XS))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .rounded_none()
                .cursor_pointer()
                .hover(|s| s.bg(gpui::Background::from(gpui::rgb(theme.bg_hover))))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        this.luna_ui.skills =
                            meow_engine::luna::SkillRegistry::new().with_loaded_state();
                        this.luna_ui
                            .settings_status
                            .replace("Marketplace pulled".to_string());
                        this.push_toast(
                            crate::toast::ToastKind::Success,
                            "Marketplace catalog refreshed",
                            mut_cx,
                        );
                        mut_cx.notify();
                    }),
                )
                .child("↻ Pull Marketplace"),
        )
}

/// Built-in skill catalog (always available offline).
pub(crate) fn builtin_catalog() -> Vec<CatalogEntry> {
    vec![
        CatalogEntry {
            name: "rust-qa".to_string(),
            version: "0.1.0".to_string(),
            author: "meow".to_string(),
            description: "Review Rust code for quality, safety, and idioms".to_string(),
            skill_url: "https://raw.githubusercontent.com/meow/skills/main/rust-qa/SKILL.md"
                .to_string(),
            tags: vec!["rust".to_string(), "qa".to_string()],
        },
        CatalogEntry {
            name: "gpui-ui".to_string(),
            version: "0.1.0".to_string(),
            author: "meow".to_string(),
            description: "Audit GPUI/Kit UI components for accessibility and polish".to_string(),
            skill_url: "https://raw.githubusercontent.com/meow/skills/main/gpui-ui/SKILL.md"
                .to_string(),
            tags: vec!["ui".to_string(), "gpui".to_string()],
        },
        CatalogEntry {
            name: "git-pr-review".to_string(),
            version: "0.1.0".to_string(),
            author: "meow".to_string(),
            description: "Review GitHub pull requests and draft responses".to_string(),
            skill_url: "https://raw.githubusercontent.com/meow/skills/main/git-pr-review/SKILL.md"
                .to_string(),
            tags: vec!["git".to_string(), "review".to_string(), "pr".to_string()],
        },
        CatalogEntry {
            name: "security-audit".to_string(),
            version: "0.1.0".to_string(),
            author: "meow".to_string(),
            description: "Security audit for OWASP Top 10 vulnerabilities".to_string(),
            skill_url: "https://raw.githubusercontent.com/meow/skills/main/security-audit/SKILL.md"
                .to_string(),
            tags: vec!["security".to_string(), "audit".to_string()],
        },
        CatalogEntry {
            name: "test-writer".to_string(),
            version: "0.1.0".to_string(),
            author: "meow".to_string(),
            description: "Generate unit and integration tests for Rust code".to_string(),
            skill_url: "https://raw.githubusercontent.com/meow/skills/main/test-writer/SKILL.md"
                .to_string(),
            tags: vec!["test".to_string(), "rust".to_string()],
        },
        CatalogEntry {
            name: "refactor-clean".to_string(),
            version: "0.1.0".to_string(),
            author: "meow".to_string(),
            description: "Refactor code following clean-code principles".to_string(),
            skill_url: "https://raw.githubusercontent.com/meow/skills/main/refactor-clean/SKILL.md"
                .to_string(),
            tags: vec!["refactor".to_string(), "clean".to_string()],
        },
    ]
}

/// One marketplace row with install button.
pub(crate) fn render_marketplace_row(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    entry: &CatalogEntry,
) -> Div {
    let entry = entry.clone();
    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .rounded_none()
        .text_size(px(11.0))
        .text_color(gpui::rgb(theme.foreground))
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(entry.name.clone()),
        )
        .child(div().flex_1())
        .child(
            div()
                .text_size(px(9.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(entry.description.clone()),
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
                .child("install")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |_this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        let url = entry.skill_url.clone();
                        mut_cx
                            .spawn(async move |view, cx| {
                                let res = cx
                                    .background_executor()
                                    .spawn(
                                        async move { Marketplace::new(None).install_skill(&url) },
                                    )
                                    .await;
                                let _ = view.update(cx, |this, cx| {
                                    match res {
                                        Ok(installed_name) => {
                                            this.luna_ui.skills =
                                                meow_engine::luna::SkillRegistry::new()
                                                    .with_loaded_state();
                                            this.luna_ui.skills.set_enabled(&installed_name, true);
                                            this.push_toast(
                                                crate::toast::ToastKind::Success,
                                                format!("Installed skill: {installed_name}"),
                                                cx,
                                            );
                                        }
                                        Err(e) => {
                                            this.push_toast(
                                                crate::toast::ToastKind::Error,
                                                format!("Skill install failed: {e}"),
                                                cx,
                                            );
                                        }
                                    }
                                    cx.notify();
                                });
                            })
                            .detach();
                    }),
                ),
        )
}
