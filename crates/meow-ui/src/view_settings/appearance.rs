//! Appearance section rows for the Preferences modal.

use crate::theme::ThemeEngine;
use crate::view::EditorView;
use crate::view_settings::helpers::{bool_label, chip, kind_pill, number_controls, value_badge};
use gpui::prelude::FluentBuilder;
use gpui::{Background, ParentElement, Styled, div, px};

/// A row in the Appearance section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppearanceRow {
    Theme,
    FontSize,
    LineHeight,
    RelativeLineNumbers,
    Minimap,
    SoftWrap,
}

/// All appearance rows, in display order.
pub(crate) fn appearance_rows(
    _view: &EditorView,
    _engine: &ThemeEngine,
    _preview_def: Option<&meow_core::theme::ThemeDef>,
) -> Vec<AppearanceRow> {
    vec![
        AppearanceRow::Theme,
        AppearanceRow::FontSize,
        AppearanceRow::LineHeight,
        AppearanceRow::RelativeLineNumbers,
        AppearanceRow::Minimap,
        AppearanceRow::SoftWrap,
    ]
}

/// Render a single appearance row.
pub(crate) fn render_appearance_row(
    view: &EditorView,
    theme: &crate::theme::Theme,
    engine: &ThemeEngine,
    preview_def: Option<&meow_core::theme::ThemeDef>,
    row: AppearanceRow,
    is_sel: bool,
) -> gpui::Div {
    let ink = theme.accent_fg();
    let base = div()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .h(px(crate::tokens::MODAL_ROW_H))
        .min_h(px(crate::tokens::MODAL_ROW_H))
        .px(px(crate::tokens::SPACE_LG))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(crate::tokens::SPACE_MD))
        .cursor_pointer()
        .rounded_none()
        .text_color(if is_sel {
            gpui::rgb(ink)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if is_sel {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::transparent_black())
        })
        .border_l(px(2.0))
        .border_color(gpui::transparent_black());

    match row {
        AppearanceRow::Theme => {
            let name = preview_def
                .map(|d| d.name.clone())
                .unwrap_or_else(|| current_theme_label(engine));
            let kind = preview_def
                .map(|d| d.kind)
                .unwrap_or(meow_core::theme::ThemeKind::Dark);
            base.child("Theme")
                .child(div().flex_1().min_w_0().child(name))
                .child(kind_pill(theme, kind))
                .child(value_badge(theme, &preview_id(view, engine)))
        }
        AppearanceRow::FontSize => base
            .child("Font Size")
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(format!("{:.0} px", view.font_size)),
            )
            .child(number_controls(theme)),
        AppearanceRow::LineHeight => base
            .child("Line Height")
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(format!("{:.2}", view.line_height)),
            )
            .child(number_controls(theme)),
        AppearanceRow::RelativeLineNumbers => base
            .child("Relative Line Numbers")
            .child(div().flex_1().min_w_0())
            .child(chip(
                theme,
                bool_label(view.session.workspace.show_relative_numbers),
            )),
        AppearanceRow::Minimap => base
            .child("Minimap")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.session.workspace.minimap))),
        AppearanceRow::SoftWrap => base
            .child("Soft Wrap")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.session.workspace.wrap))),
    }
    .when(is_sel, |this| {
        this.child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .bottom(px(0.0))
                .w(px(2.0))
                .bg(Background::from(gpui::rgb(theme.accent))),
        )
    })
}

/// Toggle the selected appearance row.
pub(crate) fn toggle_appearance(
    view: &mut EditorView,
    _cx: &mut gpui::Context<EditorView>,
    row: AppearanceRow,
) {
    match row {
        AppearanceRow::Theme => {
            let ids: Vec<String> = view.theme_engine.ids();
            let cur = if view.settings_theme_preview.is_empty() {
                view.theme_engine.active_id().to_string()
            } else {
                view.settings_theme_preview.clone()
            };
            let next = ids
                .iter()
                .position(|id| id == &cur)
                .and_then(|i| ids.get((i + 1) % ids.len()).cloned())
                .unwrap_or_default();
            if !next.is_empty() {
                let next_id = next.clone();
                view.settings_theme_preview = next;
                view.theme_engine.preview(
                    view.theme_engine
                        .available
                        .iter()
                        .find(|t| t.id == next_id)
                        .cloned()
                        .unwrap_or_else(|| view.theme_engine.available.first().cloned().unwrap()),
                );
                view.theme = view.theme_engine.current_theme().clone();
            }
        }
        AppearanceRow::RelativeLineNumbers => {
            view.session.workspace.show_relative_numbers =
                !view.session.workspace.show_relative_numbers;
        }
        AppearanceRow::Minimap => {
            view.session.workspace.minimap = !view.session.workspace.minimap;
        }
        AppearanceRow::SoftWrap => {
            view.session.workspace.wrap = !view.session.workspace.wrap;
        }
        AppearanceRow::FontSize | AppearanceRow::LineHeight => {}
    }
}

/// Adjust a numeric appearance row by `delta` (-1 or +1).
pub(crate) fn adjust_appearance_number(
    view: &mut EditorView,
    _cx: &mut gpui::Context<EditorView>,
    row: AppearanceRow,
    delta: isize,
) {
    match row {
        AppearanceRow::FontSize => {
            let step: f64 = 1.0;
            let new_size = (view.font_size as f64 + (delta as f64 * step)).clamp(8.0, 72.0) as f32;
            view.font_size = new_size;
        }
        AppearanceRow::LineHeight => {
            let step: f64 = 0.05;
            let new_lh = (view.line_height as f64 + (delta as f64 * step)).clamp(1.1, 2.2) as f32;
            view.line_height = new_lh;
        }
        _ => {}
    }
}

/// The preview id shown in the theme value badge (falls back to active id).
fn preview_id(view: &EditorView, engine: &ThemeEngine) -> String {
    if !view.settings_theme_preview.is_empty() {
        view.settings_theme_preview.clone()
    } else {
        engine.active_id().to_string()
    }
}

/// Current theme label for display when no preview def is available.
fn current_theme_label(engine: &ThemeEngine) -> String {
    engine
        .available
        .iter()
        .find(|t| t.id == engine.active_id())
        .map(|t| t.name.clone())
        .unwrap_or_else(|| engine.active_id().to_string())
}
