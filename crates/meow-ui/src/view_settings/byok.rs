//! AI & BYOK settings section for the Preferences modal.
//!
//! Shows the active BYOK provider, masked key status, Local-Only Mode, and a
//! row that opens the full Luna BYOK settings panel in the Luna dock. Kept
//! deliberately small: all key entry lives in the Luna dock settings panel;
//! this section surfaces status and a shortcut into it.

use crate::view::EditorView;
use crate::view_settings::helpers::{bool_label, chip};
use gpui::{Background, ParentElement, Styled, div, px};

/// A row in the AI & BYOK section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ByokRow {
    Provider,
    ApiKey,
    LocalOnly,
    FimEnabled,
    OpenLunaSettings,
}

/// All AI & BYOK rows, in display order.
pub(crate) fn byok_rows(view: &EditorView) -> Vec<ByokRow> {
    let _ = view;
    vec![
        ByokRow::Provider,
        ByokRow::ApiKey,
        ByokRow::LocalOnly,
        ByokRow::FimEnabled,
        ByokRow::OpenLunaSettings,
    ]
}

/// Render a single AI & BYOK row.
pub(crate) fn render_byok_row(
    view: &EditorView,
    theme: &crate::theme::Theme,
    row: ByokRow,
    is_sel: bool,
) -> gpui::Div {
    let ink = theme.accent_fg();
    let base = div()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .h(px(crate::tokens::MODAL_ROW_H))
        .min_h(px(crate::tokens::SPACE_LG))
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

    let config = &view.luna.config;
    let profile = config.profile().cloned().unwrap_or_default();
    let masked = config.api_key_masked();

    match row {
        ByokRow::Provider => base
            .child("AI Provider")
            .child(div().flex_1().min_w_0().child(profile.kind.label()))
            .child(chip(theme, profile.kind.label())),
        ByokRow::ApiKey => {
            let key_label = masked.as_deref().unwrap_or("•••• not configured");
            base.child("API Key")
                .child(div().flex_1().min_w_0())
                .child(chip(theme, key_label))
        }
        ByokRow::LocalOnly => base
            .child("Local-Only Mode")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(config.local_only))),
        ByokRow::FimEnabled => base
            .child("AI Inline Completions (FIM)")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, bool_label(view.settings_fim_enabled))),
        ByokRow::OpenLunaSettings => base
            .child("Open Luna BYOK Settings")
            .child(div().flex_1().min_w_0())
            .child(chip(theme, "Configure provider →")),
    }
}

/// Handle toggling a BYOK row. `OpenLunaSettings` opens the Luna dock settings
/// panel; the others are read-only status chips.
pub(crate) fn toggle_byok(
    view: &mut EditorView,
    _cx: &mut gpui::Context<EditorView>,
    row: ByokRow,
) {
    if row == ByokRow::OpenLunaSettings {
        view.luna_ui.settings_open = true;
        view.luna_ui.settings_populated = false;
        view.focus_stack
            .push(crate::focus_stack::UiLayer::LunaSettings);
    } else if row == ByokRow::FimEnabled {
        view.settings_fim_enabled = !view.settings_fim_enabled;
    }
}
