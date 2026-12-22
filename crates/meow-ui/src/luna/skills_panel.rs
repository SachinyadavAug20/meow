//! Skills tab panel for the Luna dock.
//!
//! Shows installed skills with toggle toggles, search/install from marketplace,
//! and export actions. Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{CatalogEntry, Marketplace, SkillManifest, SkillSource};

/// Render the Skills tab content.
pub(crate) fn render_skills_panel(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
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
                .child("Skills"),
        )
        .child(render_skills_list(view, cx, theme))
        .child(render_marketplace_search(view, cx, theme))
}

/// Render the installed skills list with toggle toggles.
fn render_skills_list(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    // Clone owned data to avoid borrow conflicts with the UI context.
    let enabled: Vec<SkillManifest> = view.luna_ui.skills.enabled().into_iter().cloned().collect();
    let disabled: Vec<SkillManifest> = view
        .luna_ui
        .skills
        .all()
        .iter()
        .filter(|m| !m.enabled)
        .map(|m| (*m).clone())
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
                .child("Installed skills")
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("toggle"),
                ),
        )
        .children(
            enabled
                .iter()
                .enumerate()
                .map(|(i, m)| render_skill_row(cx, theme, view, i, m, true)),
        )
        .children(
            disabled
                .iter()
                .enumerate()
                .map(|(i, m)| render_skill_row(cx, theme, view, i, m, false)),
        )
}

/// One skill row with toggle toggle.
fn render_skill_row(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &mut EditorView,
    _index: usize,
    m: &SkillManifest,
    enabled: bool,
) -> Div {
    // Clone owned data for the closure.
    let name = m.name.clone();
    let source_label = match m.source {
        SkillSource::Workspace => "workspace",
        SkillSource::User => "user",
        SkillSource::Marketplace { .. } => "marketplace",
    };
    let enabled_initial = enabled;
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
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .text_color(if enabled_initial {
                    gpui::rgb(theme.accent_fg())
                } else {
                    gpui::rgb(theme.fg_muted)
                })
                .bg(if enabled_initial {
                    gpui::Background::from(gpui::rgb(theme.accent))
                } else {
                    gpui::Background::from(gpui::rgb(theme.bg_panel))
                })
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(if enabled_initial { "on" } else { "off" })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        this.luna_ui.skills.set_enabled(&name, !enabled_initial);
                        mut_cx.notify();
                    }),
                ),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(m.name.clone()),
        )
        .child(div().flex_1())
        .child(
            div()
                .text_size(px(9.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(source_label),
        )
}

/// Render the marketplace search panel.
fn render_marketplace_search(
    _view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    // Clone owned entries to avoid borrow conflicts with the UI context.
    let entries: Vec<CatalogEntry> = Marketplace::new(None).search("").entries.to_vec();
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
                        .child("search + install"),
                ),
        )
        .children(
            entries
                .iter()
                .map(|e| render_marketplace_row(cx, theme, _view, e)),
        )
}

/// One marketplace row with install button.
fn render_marketplace_row(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _view: &mut EditorView,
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
                    cx.listener(move |this, _, _, mut_cx| {
                        if let Ok(name) = Marketplace::new(None).install_skill(&entry.skill_url) {
                            this.luna_ui.skills.set_enabled(&name, true);
                        }
                        mut_cx.notify();
                    }),
                ),
        )
}
