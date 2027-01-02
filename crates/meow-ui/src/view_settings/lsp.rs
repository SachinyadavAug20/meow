//! Language Server section rows for the Preferences modal.
//!
//! Lists every known language server with its install status
//! (`installed` / `not found`) and an enable/disable toggle. Toggles are
//! held in a working copy on [`EditorView`] (`settings_lsp`) and applied when
//! the modal is saved.

use crate::view::EditorView;
use crate::view_settings::helpers::chip;
use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_lsp::{find_binary_in_path, registry};

/// A row in the Language Servers section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LspRow {
    pub(crate) index: usize,
}

/// All language-server rows, in registry order.
pub(crate) fn lsp_rows(_view: &EditorView) -> Vec<LspRow> {
    let specs = registry::all_specs();
    (0..specs.len()).map(|i| LspRow { index: i }).collect()
}

/// The default working copy: every known language server enabled.
pub(crate) fn default_settings_lsp() -> Vec<(String, bool)> {
    registry::all_specs()
        .into_iter()
        .map(|spec| (spec.language_id.to_string(), true))
        .collect()
}

/// Render a single language-server row.
pub(crate) fn render_lsp_row(
    view: &EditorView,
    theme: &crate::theme::Theme,
    row: LspRow,
    _is_sel: bool,
) -> gpui::Div {
    let specs = registry::all_specs();
    let Some(spec) = specs.get(row.index) else {
        // Index out of range (specs changed between renders): render an empty
        // row rather than panicking.
        return div();
    };
    let enabled = view
        .settings_lsp
        .iter()
        .find(|(id, _)| id == spec.language_id)
        .map(|(_, e)| *e)
        .unwrap_or(true);
    let installed = find_binary_in_path(spec.binary).is_some()
        || spec
            .fallback_binaries
            .iter()
            .any(|b| find_binary_in_path(b).is_some());
    let status = if installed { "installed" } else { "not found" };
    let status_color = if installed {
        theme.success
    } else {
        theme.warning
    };

    let ink = theme.accent_fg();
    div()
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
        .text_color(if _is_sel {
            gpui::rgb(ink)
        } else {
            gpui::rgb(theme.fg_secondary)
        })
        .bg(if _is_sel {
            Background::from(gpui::rgb(theme.accent))
        } else {
            Background::from(gpui::transparent_black())
        })
        .border_l(px(2.0))
        .border_color(gpui::transparent_black())
        .child(spec.language_id.to_string())
        .child(div().flex_1().min_w_0())
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(crate::tokens::SPACE_XS))
                .child(chip(
                    theme,
                    crate::view_settings::helpers::bool_label(enabled),
                ))
                .child(status_pill(theme, status, status_color)),
        )
}

/// Toggle the selected language-server row.
pub(crate) fn toggle_lsp(view: &mut EditorView, _cx: &mut gpui::Context<EditorView>, row: LspRow) {
    let specs = registry::all_specs();
    let spec = match specs.get(row.index) {
        Some(s) => s,
        None => return,
    };
    if let Some(entry) = view
        .settings_lsp
        .iter_mut()
        .find(|(id, _)| id == spec.language_id)
    {
        entry.1 = !entry.1;
    }
}

/// Small status pill showing installed / not found.
fn status_pill(theme: &crate::theme::Theme, text: &str, color: u32) -> Div {
    div()
        .h(px(18.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .px(px(crate::tokens::SPACE_XS))
        .rounded_none()
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(color))
        .text_size(px(crate::tokens::TEXT_MICRO))
        .font_weight(FontWeight::BOLD)
        .text_color(gpui::rgb(color))
        .child(text.to_string())
}
