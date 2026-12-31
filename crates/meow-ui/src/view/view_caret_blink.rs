//! Secondary-input focus helpers and caret blink timer for `EditorView`.
//!
//! Extracted from `view_luna_focus.rs` to keep both files well under the
//! 300 LOC hard cap.

use crate::focus_stack::{DialogKind, ModalKind, UiLayer};
use crate::luna::state::LunaInputField;
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use meow_core::Mode;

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
    /// Switch focus cleanly to the Source Control commit input and start caret blink.
    pub(crate) fn focus_git_commit(&mut self, cx: &mut gpui::Context<EditorView>) {
        self.split.focus_left();
        self.clear_pane_input_flags();
        self.git_sidebar.focused_commit = true;
        self.focus_stack.focus_pane(UiLayer::GitCommit);
        self.reset_composer_blink(cx);
    }

    /// Switch focus cleanly to the Command Runner input and start caret blink.
    pub(crate) fn focus_command_runner(&mut self, cx: &mut gpui::Context<EditorView>) {
        self.split.focus_left();
        self.clear_pane_input_flags();
        self.runner.tab = BottomDrawerTab::Runner;
        self.runner.focused_input = true;
        self.focus_stack.focus_pane(UiLayer::CommandRunner);
        self.reset_composer_blink(cx);
    }

    /// Returns `true` when any non-editor text input currently owns a blinking caret.
    pub(crate) fn has_active_secondary_caret(&self) -> bool {
        self.luna_ui.composer_focused
            || self.git_sidebar.focused_commit
            || self.runner.focused_input
            || self.luna_ui.focused_luna_field == Some(LunaInputField::SkillsSearch)
            || self.luna_ui.settings_open
            || self.luna_ui.inline_edit_open
            || self.find_replace_open
            || self.outline_filter_focused
            || self.session.completion_state.rename.visible
            || matches!(self.active_dialog_kind(), Some(DialogKind::SaveAs))
            || self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| e.prompt.is_some())
            || matches!(
                self.session.vim.mode,
                Mode::Command | Mode::Search { .. } | Mode::FilePicker | Mode::LiveGrep
            )
            || ALL_MODALS.iter().any(|&m| self.modal_active(m))
    }

    /// Restart the shared secondary-input caret blink timer (530ms).
    pub(crate) fn reset_composer_blink(&mut self, cx: &mut gpui::Context<EditorView>) {
        self.luna_ui.composer_blink_on = true;
        self.luna_ui.composer_blink_gen = self.luna_ui.composer_blink_gen.wrapping_add(1);
        let blink_gen = self.luna_ui.composer_blink_gen;
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(530))
                    .await;
                let should_stop = match weak.upgrade() {
                    Some(view) => view
                        .update(cx, |view, _cx| {
                            !view.has_active_secondary_caret()
                                || view.luna_ui.composer_blink_gen != blink_gen
                        })
                        .unwrap_or(true),
                    None => return,
                };
                if should_stop {
                    return;
                }
                if let Some(view) = weak.upgrade() {
                    view.update(cx, |view, inner_cx| {
                        view.luna_ui.composer_blink_on = !view.luna_ui.composer_blink_on;
                        inner_cx.notify();
                    })
                    .ok();
                } else {
                    return;
                }
            }
        })
        .detach();
    }
}
