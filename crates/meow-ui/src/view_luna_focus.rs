//! Focus helpers for EditorView: unified `FocusStack` reconciliation, LIFO
//! Esc dismissal, pane focus switching, and the composer caret blink timer.

use crate::focus_stack::{DialogKind, ModalKind, UiLayer};
use crate::luna::dock_tabs::LunaTab;
use crate::luna::state::LunaInputField;
use crate::runner_state::BottomDrawerTab;
use crate::split_state::SplitPane;
use crate::view::EditorView;
use meow_core::Mode;
use meow_engine::session_dialog::ConfirmDialog;

const ALL_MODALS: [ModalKind; 11] = [
    ModalKind::Palette,
    ModalKind::FuzzyFinder,
    ModalKind::LiveGrep,
    ModalKind::ThemePicker,
    ModalKind::Symbols,
    ModalKind::WsSymbols,
    ModalKind::Keybindings,
    ModalKind::Branches,
    ModalKind::Snippets,
    ModalKind::GotoLine,
    ModalKind::RecentWorkspaces,
];

impl EditorView {
    /// Returns `true` when the primary code editor pane owns keyboard focus.
    pub(crate) fn editor_has_focus(&self) -> bool {
        self.focused && self.focus_stack.top() == UiLayer::Editor
    }

    /// Returns `true` when the secondary split pane owns keyboard focus.
    pub(crate) fn secondary_editor_has_focus(&self) -> bool {
        self.focused && self.focus_stack.top() == UiLayer::SplitSecondary
    }

    /// Returns `true` when Luna owns keyboard focus.
    pub(crate) fn luna_has_focus(&self) -> bool {
        self.focused
            && self.luna_ui.luna_open
            && matches!(
                self.focus_stack.top(),
                UiLayer::LunaChat
                    | UiLayer::LunaMention
                    | UiLayer::LunaSettings
                    | UiLayer::LunaHistory
                    | UiLayer::LunaSkillsSearch
            )
    }

    /// Switch focus cleanly to the primary editor pane without closing visible
    /// sidebars/docks, clearing stacked modals and unfocusing text inputs.
    pub(crate) fn focus_editor_pane(&mut self) {
        self.split.focus_left();
        self.clear_pane_input_flags();
        self.focus_stack.focus_pane(UiLayer::Editor);
    }

    /// Switch focus cleanly to the secondary split editor pane.
    pub(crate) fn focus_secondary_pane(&mut self) {
        self.split.focus_right();
        self.clear_pane_input_flags();
        self.focus_stack.focus_pane(UiLayer::SplitSecondary);
    }

    /// Switch focus cleanly to the Luna dock chat composer.
    pub(crate) fn focus_luna_pane(&mut self) {
        self.split.focus_left();
        self.clear_pane_input_flags();
        self.luna_ui.composer_focused = true;
        self.focus_stack.focus_pane(UiLayer::LunaChat);
    }

    pub(crate) fn clear_pane_input_flags(&mut self) {
        self.luna_ui.composer_focused = false;
        self.luna_ui.focused_luna_field = None;
        self.git_sidebar.focused_commit = false;
        self.runner.focused_input = false;
        self.outline_filter_focused = false;
    }

    pub(crate) fn modal_active(&self, kind: ModalKind) -> bool {
        match kind {
            ModalKind::Palette => self.palette_open,
            ModalKind::FuzzyFinder => self.session.vim.mode == Mode::FilePicker,
            ModalKind::LiveGrep => self.session.vim.mode == Mode::LiveGrep,
            ModalKind::ThemePicker => self.theme_picker_open,
            ModalKind::Symbols => self.symbol_picker.open,
            ModalKind::WsSymbols => self.ws_symbol_picker.open,
            ModalKind::Keybindings => self.keybindings_open,
            ModalKind::Branches => self.branch_picker.open,
            ModalKind::Snippets => self.snippet_picker.open,
            ModalKind::GotoLine => self.goto_line_input.is_some(),
            ModalKind::RecentWorkspaces => self.recent_picker.open,
            ModalKind::Settings => self.settings_open,
        }
    }

    pub(crate) fn active_dialog_kind(&self) -> Option<DialogKind> {
        match &self.session.dialog_state.dialog {
            Some(ConfirmDialog::SaveAs { .. }) => Some(DialogKind::SaveAs),
            Some(_) => Some(DialogKind::UnsavedChanges),
            None => None,
        }
    }

    /// Reconcile `self.focus_stack` with legacy boolean/mode flags so direct
    /// state mutations (QA fixtures, engine dialogs, mouse clicks) never desync.
    pub(crate) fn reconcile_focus_stack(&mut self) {
        let dialog_layer = self.active_dialog_kind();
        let layers_to_check = self.focus_stack.layers().to_vec();
        for layer in layers_to_check {
            if !self.is_layer_backing_active(layer, dialog_layer) {
                self.focus_stack.remove(layer);
            }
        }

        let checks: [(bool, UiLayer); 12] = [
            (
                self.split.enabled
                    && !self.luna_ui.luna_open
                    && self.split.active_pane == SplitPane::Right,
                UiLayer::SplitSecondary,
            ),
            (
                self.session.vim.mode == Mode::FileExplorer,
                UiLayer::Explorer,
            ),
            (
                self.git_sidebar.open && self.git_sidebar.focused_commit,
                UiLayer::GitCommit,
            ),
            (
                self.runner.open
                    && self.runner.focused_input
                    && self.runner.tab == BottomDrawerTab::Runner,
                UiLayer::CommandRunner,
            ),
            (
                self.runner.open
                    && matches!(
                        self.runner.tab,
                        BottomDrawerTab::Problems | BottomDrawerTab::Todos
                    ),
                UiLayer::ProblemsDrawer,
            ),
            (self.find_replace_open, UiLayer::FindReplace),
            (
                self.luna_ui.luna_open && self.luna_ui.composer_focused,
                UiLayer::LunaChat,
            ),
            (
                self.luna_ui.luna_open && self.luna_ui.history_open,
                UiLayer::LunaHistory,
            ),
            (
                self.luna_ui.luna_open && self.luna_ui.settings_open,
                UiLayer::LunaSettings,
            ),
            (
                self.luna_ui.luna_open
                    && self.luna_ui.tab == LunaTab::Skills
                    && self.luna_ui.focused_luna_field == Some(LunaInputField::SkillsSearch),
                UiLayer::LunaSkillsSearch,
            ),
            (
                self.luna_ui.luna_open && self.luna_ui.mention_query.is_some(),
                UiLayer::LunaMention,
            ),
            (self.luna_ui.inline_edit_open, UiLayer::InlineEdit),
        ];
        for (active, layer) in checks {
            if active && !self.focus_stack.contains(layer) {
                self.focus_stack.push(layer);
            }
        }
        for kind in ALL_MODALS {
            if self.modal_active(kind) && !self.focus_stack.contains(UiLayer::Modal(kind)) {
                self.focus_stack.push(UiLayer::Modal(kind));
            }
        }
        if let Some(d) = dialog_layer {
            self.focus_stack.push(UiLayer::Dialog(d));
        }
        if self.session.completion_state.rename.visible {
            self.focus_stack
                .push(UiLayer::Dialog(DialogKind::LspRename));
        }
    }

    fn is_layer_backing_active(&self, layer: UiLayer, dialog_layer: Option<DialogKind>) -> bool {
        match layer {
            UiLayer::Editor => true,
            UiLayer::SplitSecondary => {
                self.split.enabled
                    && !self.luna_ui.luna_open
                    && self.split.active_pane == SplitPane::Right
            }
            UiLayer::Explorer => self.session.vim.mode == Mode::FileExplorer,
            UiLayer::GitCommit => self.git_sidebar.open && self.git_sidebar.focused_commit,
            UiLayer::CommandRunner => {
                self.runner.open
                    && self.runner.focused_input
                    && self.runner.tab == BottomDrawerTab::Runner
            }
            UiLayer::ProblemsDrawer => {
                self.runner.open
                    && matches!(
                        self.runner.tab,
                        BottomDrawerTab::Problems | BottomDrawerTab::Todos
                    )
            }
            UiLayer::FindReplace => self.find_replace_open,
            UiLayer::LunaChat => self.luna_ui.luna_open && self.luna_ui.composer_focused,
            UiLayer::LunaMention => self.luna_ui.luna_open && self.luna_ui.mention_query.is_some(),
            UiLayer::LunaSettings => self.luna_ui.luna_open && self.luna_ui.settings_open,
            UiLayer::LunaHistory => self.luna_ui.luna_open && self.luna_ui.history_open,
            UiLayer::LunaSkillsSearch => {
                self.luna_ui.luna_open
                    && self.luna_ui.tab == LunaTab::Skills
                    && self.luna_ui.focused_luna_field == Some(LunaInputField::SkillsSearch)
            }
            UiLayer::TabContextMenu => self.tab_context_menu.is_some(),
            UiLayer::InlineEdit => self.luna_ui.inline_edit_open,
            UiLayer::Modal(kind) => self.modal_active(kind),
            UiLayer::Dialog(DialogKind::LspRename) => self.session.completion_state.rename.visible,
            UiLayer::Dialog(d) => dialog_layer == Some(d),
        }
    }
}
