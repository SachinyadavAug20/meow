//! Settings modal state handling: open, close, save/persist, and keyboard input.

use crate::view::EditorView;
use crate::view_settings::{
    LspRow,
    appearance::{AppearanceRow, adjust_appearance_number, toggle_appearance},
    byok::{ByokRow, toggle_byok},
    editing::{EditingRow, adjust_editing_number, toggle_editing},
    lsp::toggle_lsp,
};
use gpui::{Context, KeyDownEvent};
use meow_core::theme::ThemeDef;

/// A single flattened settings row: its display key and the row kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsRow {
    Appearance(AppearanceRow),
    Editing(EditingRow),
    Lsp(LspRow),
    Byok(ByokRow),
}

/// Build the flattened list of settings rows.
pub(crate) fn settings_rows(
    view: &EditorView,
    engine: &crate::theme::ThemeEngine,
    preview_def: Option<&ThemeDef>,
) -> Vec<SettingsRow> {
    let mut rows: Vec<SettingsRow> = Vec::new();
    rows.extend(
        crate::view_settings::appearance::appearance_rows(view, engine, preview_def)
            .into_iter()
            .map(SettingsRow::Appearance),
    );
    rows.extend(
        crate::view_settings::editing::editing_rows(view)
            .into_iter()
            .map(SettingsRow::Editing),
    );
    rows.extend(
        crate::view_settings::lsp::lsp_rows(view)
            .into_iter()
            .map(SettingsRow::Lsp),
    );
    rows.extend(
        crate::view_settings::byok::byok_rows(view)
            .into_iter()
            .map(SettingsRow::Byok),
    );
    rows
}

/// Open the Preferences modal.
pub(crate) fn open_settings(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.settings_open = true;
    view.settings_selected = 0;
    view.settings_theme_preview.clear();
    // settings_tab_size / settings_expand_tab / settings_format_on_save keep
    // their working-copy values (initialized in view_startup) until saved.
    view.settings_scroll_handle.scroll_to_item(0);
    cx.notify();
}

/// Close the Preferences modal without saving.
pub(crate) fn close_settings(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.settings_open = false;
    view.settings_theme_preview.clear();
    cx.notify();
}

/// Save settings (persist + apply) and close the modal.
pub(crate) fn settings_save_and_close(view: &mut EditorView, cx: &mut Context<EditorView>) {
    settings_save(view, cx);
    close_settings(view, cx);
}

/// Persist the current settings to the global config and apply them live.
pub(crate) fn settings_save(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let root = view.session.workspace.root_dir.clone().unwrap_or_default();
    let mut config = meow_engine::config::resolve_config(&root);

    // --- Appearance ---
    if let Some(theme_cfg) = &mut config.theme {
        // Commit any live theme preview as the active theme.
        if !view.settings_theme_preview.is_empty() {
            view.theme_engine.switch(&view.settings_theme_preview);
            view.settings_theme_preview.clear();
            view.theme = view.theme_engine.current_theme().clone();
        }
        theme_cfg.theme = Some(view.theme_engine.active_id().to_string());
    }
    if let Some(font_cfg) = &mut config.font {
        font_cfg.font_size = Some(view.font_size);
        font_cfg.line_height = Some(view.line_height);
    }
    // --- Editing ---
    if let Some(ed) = &mut config.editor {
        ed.wrap = Some(view.session.workspace.wrap);
        ed.minimap = Some(view.session.workspace.minimap);
        ed.autopairs = Some(view.session.workspace.autopairs);
        ed.relative_line_numbers = Some(view.session.workspace.show_relative_numbers);
        ed.tab_size = Some(view.settings_tab_size);
        ed.expand_tab = Some(view.settings_expand_tab);
        ed.trim_trailing_whitespace = Some(view.settings_format_on_save);
        ed.sticky_scroll = Some(view.settings_sticky_scroll);
        ed.fim_enabled = Some(view.settings_fim_enabled);
    }

    let toml = match toml::to_string(&config) {
        Ok(t) => t,
        Err(e) => {
            view.push_toast(
                crate::toast::ToastKind::Error,
                format!("Failed to serialize settings: {e}"),
                cx,
            );
            return;
        }
    };
    let path = meow_engine::config::global_config_path();
    if let Err(e) = meow_engine::config::write_config(&path, &toml) {
        view.push_toast(
            crate::toast::ToastKind::Error,
            format!("Failed to save settings: {e}"),
            cx,
        );
        return;
    }
    // Apply live (theme, font, editor options) without a reload.
    view.apply_config(&config, cx);
    view.push_toast(
        crate::toast::ToastKind::Success,
        "Settings saved".to_string(),
        cx,
    );
}

/// Handle keyboard input while the Preferences modal is open.
///
/// Returns `true` when the keystroke was consumed by the modal.
pub(crate) fn handle_settings_key(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    if !view.settings_open {
        return false;
    }
    let key = event.keystroke.key.as_str();

    match key {
        "escape" => {
            settings_save_and_close(view, cx);
            true
        }
        "enter" | " " => {
            settings_toggle_selected(view, cx);
            true
        }
        "up" | "k" => {
            view.settings_selected = view.settings_selected.saturating_sub(1);
            cx.notify();
            true
        }
        "down" | "j" => {
            let total = settings_total(view);
            if view.settings_selected < total.saturating_sub(1) {
                view.settings_selected += 1;
            }
            cx.notify();
            true
        }
        "-" => {
            settings_adjust_number(view, -1, cx);
            true
        }
        "=" | "plus" => {
            settings_adjust_number(view, 1, cx);
            true
        }
        _ => false,
    }
}

/// Toggle the currently selected row (checkbox / switch behavior).
fn settings_toggle_selected(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let engine = &view.theme_engine;
    let preview_id = if view.settings_theme_preview.is_empty() {
        engine.active_id().to_string()
    } else {
        view.settings_theme_preview.clone()
    };
    let preview_def = engine.available.iter().find(|t| t.id == preview_id);
    let rows = settings_rows(view, engine, preview_def);
    let selected = view.settings_selected.min(rows.len().saturating_sub(1));
    if let Some(row) = rows.get(selected) {
        match row {
            SettingsRow::Appearance(r) => toggle_appearance(view, cx, *r),
            SettingsRow::Editing(r) => toggle_editing(view, cx, *r),
            SettingsRow::Lsp(r) => toggle_lsp(view, cx, *r),
            SettingsRow::Byok(r) => toggle_byok(view, cx, *r),
        }
    }
}

/// Adjust the numeric value of the currently selected number row by `delta`.
fn settings_adjust_number(view: &mut EditorView, delta: isize, cx: &mut Context<EditorView>) {
    let engine = &view.theme_engine;
    let preview_id = if view.settings_theme_preview.is_empty() {
        engine.active_id().to_string()
    } else {
        view.settings_theme_preview.clone()
    };
    let preview_def = engine.available.iter().find(|t| t.id == preview_id);
    let rows = settings_rows(view, engine, preview_def);
    let selected = view.settings_selected.min(rows.len().saturating_sub(1));
    if let Some(row) = rows.get(selected) {
        match row {
            SettingsRow::Appearance(r) => adjust_appearance_number(view, cx, *r, delta),
            SettingsRow::Editing(r) => adjust_editing_number(view, cx, *r, delta),
            SettingsRow::Lsp(_) => {}
            SettingsRow::Byok(_) => {}
        }
    }
}

/// Total number of interactive settings rows.
pub(crate) fn settings_total(view: &EditorView) -> usize {
    let engine = &view.theme_engine;
    let preview_id = if view.settings_theme_preview.is_empty() {
        engine.active_id().to_string()
    } else {
        view.settings_theme_preview.clone()
    };
    let preview_def = engine.available.iter().find(|t| t.id == preview_id);
    settings_rows(view, engine, preview_def).len()
}
