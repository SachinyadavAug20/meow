//! Installed skills list: toggle toggles and Remove buttons.
//!
//! Sharp `0px` architectural grid everywhere (`rounded_none`).

use gpui::{Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px};

use crate::{theme::Theme, tokens::*, view::EditorView};
use meow_engine::luna::{Marketplace, SkillManifest, SkillSource};

/// Render the installed skills list with toggle toggles and Remove buttons.
pub(crate) fn render_skills_list(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let q = view.luna_ui.skills_search.to_lowercase();

    let enabled: Vec<SkillManifest> = view
        .luna_ui
        .skills
        .enabled()
        .into_iter()
        .filter(|m| matches_query(m, &q))
        .cloned()
        .collect();
    let disabled: Vec<SkillManifest> = view
        .luna_ui
        .skills
        .all()
        .iter()
        .filter(|m| !m.enabled && matches_query(m, &q))
        .map(|m| (*m).clone())
        .collect();

    let has_skills = !enabled.is_empty() || !disabled.is_empty();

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
                .child(if has_skills {
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child(format!("{} enabled", enabled.len()))
                } else {
                    div()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_muted))
                        .child("none")
                }),
        )
        .children(
            enabled
                .iter()
                .enumerate()
                .map(|(i, m)| render_skill_row(cx, theme, i, m, true)),
        )
        .children(
            disabled
                .iter()
                .enumerate()
                .map(|(i, m)| render_skill_row(cx, theme, i, m, false)),
        )
}

/// Whether a skill matches the search query (name or description, case-insensitive).
pub(crate) fn matches_query(m: &SkillManifest, q: &str) -> bool {
    q.is_empty() || m.name.to_lowercase().contains(q) || m.description.to_lowercase().contains(q)
}

/// One skill row with toggle toggle and optional Remove button.
pub(crate) fn render_skill_row(
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    _index: usize,
    m: &SkillManifest,
    enabled: bool,
) -> Div {
    let name = m.name.clone();
    let name_for_remove = name.clone();
    let source_label = match m.source {
        SkillSource::Workspace => "workspace",
        SkillSource::User => "user",
        SkillSource::Marketplace { .. } => "marketplace",
    };
    let is_user_installed = matches!(m.source, SkillSource::User);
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
                        mut_cx.stop_propagation();
                        this.luna_ui.skills.set_enabled(&name, !enabled_initial);
                        let verb = if enabled_initial {
                            "Disabled"
                        } else {
                            "Enabled"
                        };
                        this.push_toast(
                            crate::toast::ToastKind::Info,
                            format!("{verb} skill: {name}"),
                            mut_cx,
                        );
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
        .child(
            div()
                .text_size(px(9.0))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(source_label),
        )
        .child(div().flex_1())
        .child(if is_user_installed {
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_XS))
                .cursor_pointer()
                .rounded_none()
                .px(px(SPACE_XS))
                .py(px(SPACE_XS))
                .text_size(px(9.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(gpui::rgb(theme.error))
                .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child("Remove")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        match Marketplace::new(None).uninstall_skill(&name_for_remove) {
                            Ok(()) => {
                                this.luna_ui.skills.remove(&name_for_remove);
                                this.push_toast(
                                    crate::toast::ToastKind::Success,
                                    format!("Removed skill: {name_for_remove}"),
                                    mut_cx,
                                );
                            }
                            Err(_) => {
                                this.luna_ui.skills.set_enabled(&name_for_remove, false);
                                this.push_toast(
                                    crate::toast::ToastKind::Warning,
                                    format!("Disabled workspace skill: {name_for_remove}"),
                                    mut_cx,
                                );
                            }
                        }
                        mut_cx.notify();
                    }),
                )
        } else {
            div()
        })
}
