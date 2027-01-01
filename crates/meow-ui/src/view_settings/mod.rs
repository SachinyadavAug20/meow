//! Preferences / Settings modal.
//!
//! A clean, keyboard-navigable Preferences modal backed by
//! [`meow_engine::config::write_config`]. Changes apply immediately (live
//! preview for theme, font size, line height) and are persisted to the global
//! config (`~/.config/meow/config.toml`) when the modal is saved with `Esc`.
//!
//! Sections:
//! - **Appearance**: theme (live preview), font size, line height, relative
//!   line numbers, minimap, soft wrap.
//! - **Editing**: tab size, expand tabs, format-on-save, auto-close brackets.
//! - **Language Servers**: per-language LSP enable/disable + installed /
//!   not-found status.

mod appearance;
mod byok;
mod editing;
mod helpers;
pub(crate) mod lsp;
pub(crate) mod state;

use crate::icons::search_icon;
use crate::modal_shell::{modal_list, picker_count_badge, query_text_div, search_header};
use crate::theme::ThemeEngine;
use crate::tokens::{PICKER_LIST_H, SPACE_LG};
use crate::view::EditorView;
use appearance::render_appearance_row;
use byok::render_byok_row;
use editing::render_editing_row;
use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use lsp::LspRow;
use lsp::render_lsp_row;
use meow_core::theme::ThemeDef;
use state::{SettingsRow, settings_rows, settings_save_and_close};
pub(crate) use state::{handle_settings_key, open_settings};

/// Render the Preferences modal.
///
/// `selected` indexes the flattened list of interactive rows. `Esc` saves and
/// closes. `theme_preview` holds the theme id currently being live-previewed.
#[allow(clippy::too_many_arguments)]
pub fn render_settings_modal(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    theme: &crate::theme::Theme,
    engine: &ThemeEngine,
) -> Div {
    let current_theme_id = engine.active_id().to_string();
    let preview_id = if view.settings_theme_preview.is_empty() {
        current_theme_id.clone()
    } else {
        view.settings_theme_preview.clone()
    };
    let preview_def = engine.available.iter().find(|t| t.id == preview_id);

    let rows = settings_rows(view, engine, preview_def);
    let total = rows.len();
    let selected = view.settings_selected.min(total.saturating_sub(1));

    let viewport_w = view.viewport_w;
    let viewport_h = view.viewport_h;
    let card = sheet_card(theme, viewport_w, viewport_h)
        .child(search_header(
            theme,
            div().child(search_icon(14.0, theme.fg_muted)),
            query_text_div(theme, "Preferences", "Appearance · Editing · LSP"),
            None,
        ))
        .child(
            modal_list(settings_row_views(
                view,
                theme,
                engine,
                preview_def,
                &rows,
                selected,
            ))
            .id("settings-list")
            .overflow_y_scroll()
            .track_scroll(&view.settings_scroll_handle)
            .h(px(PICKER_LIST_H)),
        )
        .child(render_settings_footer(theme, selected, total));

    crate::picker_shell::modal_sheet(cx, card, theme, |this, cx| {
        settings_save_and_close(this, cx);
    })
}

/// Render each settings row as a view, applying selection styling.
fn settings_row_views(
    view: &EditorView,
    theme: &crate::theme::Theme,
    engine: &ThemeEngine,
    preview_def: Option<&ThemeDef>,
    rows: &[SettingsRow],
    selected: usize,
) -> Vec<Div> {
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let is_sel = i == selected;
            match row {
                SettingsRow::Appearance(r) => {
                    render_appearance_row(view, theme, engine, preview_def, *r, is_sel)
                }
                SettingsRow::Editing(r) => render_editing_row(view, theme, *r, is_sel),
                SettingsRow::Lsp(r) => render_lsp_row(view, theme, *r, is_sel),
                SettingsRow::Byok(r) => render_byok_row(view, theme, *r, is_sel),
            }
        })
        .collect()
}

/// Pinned footer: keyboard hints + selected/total badge.
fn render_settings_footer(theme: &crate::theme::Theme, selected: usize, total: usize) -> Div {
    div()
        .h(px(30.0))
        .flex_shrink_0()
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .flex()
        .items_center()
        .gap(px(14.0))
        .px(px(SPACE_LG))
        .text_size(px(crate::tokens::TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(
            div().flex().gap(px(10.0)).child(
                div()
                    .text_size(px(crate::tokens::TEXT_CHROME))
                    .child("↑↓ navigate · ␣/↵ toggle · +/- adjust · Esc save & close"),
            ),
        )
        .child(picker_count_badge(
            selected.saturating_add(1),
            total,
            "row",
            theme.accent,
        ))
}

/// Fixed-width card shell for the settings sheet, clamped to the viewport.
fn sheet_card(theme: &crate::theme::Theme, viewport_w: f32, viewport_h: f32) -> Div {
    let (w, h) = crate::responsive::clamp_modal_size(viewport_w, viewport_h, 860.0, 700.0, 16.0);
    div()
        .w(px(w))
        .max_w(gpui::relative(0.88))
        .max_h(px(h))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .border_t_2()
        .border_color(gpui::rgb(theme.accent))
        .rounded_none()
        .flex()
        .flex_col()
        .overflow_hidden()
}
