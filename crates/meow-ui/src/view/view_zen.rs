//! Zen Mode and live font zoom for distraction-free editing.
//!
//! Zen Mode hides the activity rail, sidebars, Luna dock, bottom drawer, and
//! minimap while centering the editor canvas. Exiting restores exact prior
//! panel visibility. Font zoom adjusts `font_size` within 10..=26 px with
//! instant cell/canvas recalculation.

use crate::view::EditorView;
use gpui::Context;

/// Snapshot of panel visibility taken when entering Zen Mode.
#[derive(Debug, Clone, Default)]
pub(crate) struct ZenSnapshot {
    pub sidebar_open: bool,
    pub outline_open: bool,
    pub git_sidebar_open: bool,
    pub luna_open: bool,
    pub runner_open: bool,
    pub minimap_visible: bool,
}

/// Persistent Zen Mode state, held on `EditorView`.
#[derive(Debug, Clone, Default)]
pub(crate) struct ZenState {
    pub enabled: bool,
    pub prev: ZenSnapshot,
}

impl EditorView {
    /// Toggle Zen Mode (F11). Entering snapshots panel states and hides chrome;
    /// exiting restores them exactly.
    pub(crate) fn toggle_zen_mode(&mut self, cx: &mut Context<Self>) {
        if self.zen.enabled {
            self.zen_exit();
            self.session
                .workspace
                .set_status("Zen Mode disabled".to_string());
        } else {
            self.zen_enter();
            self.session
                .workspace
                .set_status("Zen Mode enabled".to_string());
        }
        cx.notify();
    }

    /// Enter Zen Mode: snapshot current visibility, hide all chrome.
    pub(crate) fn zen_enter(&mut self) {
        self.zen.prev = ZenSnapshot {
            sidebar_open: self.session.workspace.sidebar_open,
            outline_open: self.session.workspace.outline_open,
            git_sidebar_open: self.git_sidebar.open,
            luna_open: self.luna_ui.luna_open,
            runner_open: self.runner.open,
            minimap_visible: self.session.workspace.minimap,
        };
        self.session.workspace.sidebar_open = false;
        self.session.workspace.outline_open = false;
        self.git_sidebar.open = false;
        self.luna_ui.luna_open = false;
        self.runner.open = false;
        self.session.workspace.minimap = false;
        self.zen.enabled = true;
    }

    /// Exit Zen Mode: restore exact saved panel visibility.
    fn zen_exit(&mut self) {
        self.session.workspace.sidebar_open = self.zen.prev.sidebar_open;
        self.session.workspace.outline_open = self.zen.prev.outline_open;
        self.git_sidebar.open = self.zen.prev.git_sidebar_open;
        self.luna_ui.luna_open = self.zen.prev.luna_open;
        self.runner.open = self.zen.prev.runner_open;
        self.session.workspace.minimap = self.zen.prev.minimap_visible;
        self.zen.enabled = false;
    }
}

/// Returns `true` when Zen Mode is active and chrome should be suppressed.
pub(crate) fn zen_active(view: &EditorView) -> bool {
    view.zen.enabled
}
