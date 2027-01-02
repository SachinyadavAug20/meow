//! Cohesive UI-state sub-structs extracted from [`EditorView`](crate::view::EditorView).
//!
//! Each group owns a single concern so `EditorView` stays readable and its
//! constructor in `view_startup.rs` stays compact. Moving a field into one of
//! these groups is a pure refactor: no behavior or visual change.

use meow_engine::keymap_user::UserBinding;
use std::collections::HashMap;

/// Layout and drag state for the workbench chrome: sidebar/drawer widths,
/// collapse state, zen snapshot, and active resizer drag state.
#[derive(Debug, Clone, Default)]
pub(crate) struct WorkbenchLayout {
    pub(crate) sidebar_width: f32,
    pub(crate) sidebar_drag_origin_x: f32,
    pub(crate) sidebar_drag_origin_w: f32,
    pub(crate) dragging_sidebar: bool,
    pub(crate) split_drag_origin: Option<f32>,
    pub(crate) split_resizer_x: f32,
    pub(crate) hovered_split_resizer: bool,
}

/// Navigation-related UI state: jump history UI, sticky scroll / minimap /
/// inlay hints / perf HUD toggles.
#[derive(Debug, Clone, Default)]
pub(crate) struct NavUiState {
    pub(crate) inlay_hints: HashMap<std::path::PathBuf, Vec<meow_lsp::types::LspInlayHint>>,
    pub(crate) settings_inlay_hints: bool,
    pub(crate) show_word_occurrences: bool,
}

/// Keymap UI state: user keymaps and detected conflicts.
#[derive(Debug, Clone, Default)]
pub(crate) struct KeymapUiState {
    pub(crate) user_keymaps: Vec<UserBinding>,
    pub(crate) keymap_conflicts: Vec<(String, String)>,
}
