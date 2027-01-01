//! Modal, dialog, and rename keyboard dispatch helpers extracted from
//! `view_input.rs` to keep both files under the LOC cap.

use crate::focus_stack::{DialogKind, ModalKind, UiLayer};
use crate::view::EditorView;
use crate::view::view_input_vim;
use gpui::{Context, KeyDownEvent, Window};
use meow_core::Mode;

impl EditorView {
    /// Pop the top focus layer (for Esc) and clean up its backing UI state.
    pub(crate) fn pop_top_focus_layer(&mut self, cx: &mut Context<Self>) -> bool {
        self.reconcile_focus_stack();
        let Some(layer) = self.focus_stack.pop() else {
            return false;
        };
        match layer {
            UiLayer::Editor => return false,
            UiLayer::SplitSecondary => self.split.focus_left(),
            UiLayer::Explorer => self.session.vim.mode = Mode::Normal,
            UiLayer::GitCommit => self.git_sidebar.focused_commit = false,
            UiLayer::CommandRunner => {
                self.runner.focused_input = false;
                self.runner.open = false;
                self.runner.set_active_input(String::new());
            }
            UiLayer::ProblemsDrawer => self.runner.open = false,
            UiLayer::FindReplace => {
                self.find_replace_open = false;
                self.find_replace.active_index = None;
            }
            UiLayer::LunaChat => {
                self.luna_ui.composer_focused = false;
                self.luna_ui.focused_luna_field = None;
            }
            UiLayer::LunaMention => {
                self.luna_ui.mention_query = None;
                self.luna_ui.mention_selected = 0;
            }
            UiLayer::LunaSettings => self.luna_ui.settings_open = false,
            UiLayer::LunaHistory => self.luna_ui.history_open = false,
            UiLayer::LunaSkillsSearch => {
                self.luna_ui.skills_search.clear();
                self.luna_ui.focused_luna_field = None;
            }
            UiLayer::InlineEdit => {
                self.luna_ui.inline_edit_open = false;
                self.luna_ui.inline_edit_input.clear();
            }
            UiLayer::TabContextMenu => self.tab_context_menu = None,
            UiLayer::Modal(ModalKind::Palette) => self.palette_open = false,
            UiLayer::Modal(ModalKind::FuzzyFinder | ModalKind::LiveGrep) => {
                self.session.vim.mode = Mode::Normal;
            }
            UiLayer::Modal(ModalKind::ThemePicker) => {
                self.theme_engine.cancel_preview();
                self.theme = self.theme_engine.current_theme().clone();
                self.theme_picker_open = false;
            }
            UiLayer::Modal(ModalKind::Symbols) => self.symbol_picker.open = false,
            UiLayer::Modal(ModalKind::WsSymbols) => self.ws_symbol_picker.open = false,
            UiLayer::Modal(ModalKind::Keybindings) => self.keybindings_open = false,
            UiLayer::Modal(ModalKind::Branches) => self.branch_picker.open = false,
            UiLayer::Modal(ModalKind::Snippets) => self.snippet_picker.open = false,
            UiLayer::Modal(ModalKind::GotoLine) => self.goto_line_input = None,
            UiLayer::Modal(ModalKind::RecentWorkspaces) => self.recent_picker.open = false,
            UiLayer::Modal(ModalKind::Settings) => {
                self.settings_open = false;
                self.settings_theme_preview.clear();
            }
            UiLayer::Dialog(DialogKind::UnsavedChanges | DialogKind::SaveAs) => {
                self.session.dialog_cancel();
            }
            UiLayer::Dialog(DialogKind::LspRename) => {
                self.session.completion_state.rename.dismiss();
            }
            UiLayer::Dialog(DialogKind::DeleteConfirm) => {
                self.git_sidebar.discard_confirm = None;
            }
        }
        cx.notify();
        true
    }
    /// Route keyboard input to the active `ModalKind` layer.
    pub(crate) fn handle_modal_layer_key(
        &mut self,
        kind: ModalKind,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        match kind {
            ModalKind::Keybindings => {
                if !crate::overlays::overlays_keybindings::handle_keybindings_key(self, event, cx)
                    && key == "escape"
                {
                    self.pop_top_focus_layer(cx);
                }
            }
            ModalKind::ThemePicker => {
                let _ = self.handle_theme_picker_key(event, window, cx);
            }
            ModalKind::Palette => {
                if crate::view::view_palette::handle_palette_key(self, event, cx) {
                    window.focus(&self.focus_handle);
                }
            }
            ModalKind::FuzzyFinder => {
                if !self.handle_file_picker_nav(&event.keystroke, cx)
                    && !self.handle_quick_open_prefix(window, event, cx)
                {
                    view_input_vim::handle_vim_engine_key(self, event, window, cx);
                }
            }
            ModalKind::LiveGrep => {
                self.handle_live_grep_key(&event.keystroke, window, cx);
            }
            ModalKind::Symbols => {
                let _ = self.handle_symbol_sheet_key(&event.keystroke, cx);
            }
            ModalKind::WsSymbols => {
                let _ = self.handle_ws_symbol_picker_key(&event.keystroke, cx);
            }
            ModalKind::Branches => {
                let _ = self.handle_branch_picker_key(&event.keystroke, cx);
            }
            ModalKind::Snippets => {
                let _ = self.handle_snippet_picker_key(&event.keystroke, cx);
            }
            ModalKind::GotoLine => {
                let _ = self.handle_goto_line_key(&event.keystroke, cx);
            }
            ModalKind::RecentWorkspaces => {
                let _ = self.handle_recent_picker_key(&event.keystroke, cx);
            }
            ModalKind::Settings => {
                let _ = crate::view_settings::handle_settings_key(self, event, cx);
            }
        }
    }

    /// Route keyboard input to the inline `grn` LSP rename dialog.
    pub(crate) fn handle_rename_dialog_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        match key {
            "enter" => {
                let new_name = self.session.completion_state.rename.input.clone();
                self.confirm_rename(cx, new_name);
            }
            "escape" => {
                self.pop_top_focus_layer(cx);
            }
            "backspace" => {
                self.session.completion_state.rename.input.pop();
                cx.notify();
            }
            _ if !keystroke.modifiers.control && !keystroke.modifiers.alt => {
                let ch = keystroke
                    .key_char
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or_else(|| (key.len() == 1).then_some(key));
                if let Some(text) = ch {
                    for c in text.chars().filter(|c| !c.is_control()) {
                        self.session.completion_state.rename.input.push(c);
                    }
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    /// Route keyboard input to Luna sub-layers (`LunaChat`, `LunaMention`,
    /// `LunaSettings`, `LunaHistory`, `LunaSkillsSearch`).
    pub(crate) fn handle_luna_layer_key(
        &mut self,
        top: crate::focus_stack::UiLayer,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::focus_stack::UiLayer;
        if self.handle_pane_escape_chords(&event.keystroke, cx) {
            return;
        }
        window.focus(&self.focus_handle);
        if event.keystroke.key.as_str() == "escape" {
            if top == UiLayer::LunaChat && self.luna_ui.custom_qid.is_some() {
                let _ = crate::luna::composer_input::handle_luna_question_input(self, event, cx);
            } else {
                self.pop_top_focus_layer(cx);
            }
            return;
        }
        match top {
            UiLayer::LunaSkillsSearch => {
                self.handle_skills_search_key(event, cx);
                self.reset_composer_blink(cx);
            }
            UiLayer::LunaSettings => {
                let _ = crate::luna::composer_input::handle_luna_settings_input(self, event, cx);
            }
            UiLayer::LunaMention => {
                let _ = crate::luna::mention_picker::handle_mention_input(self, event, cx);
                self.reset_composer_blink(cx);
            }
            UiLayer::LunaHistory => {}
            UiLayer::LunaChat => {
                if self.luna_ui.custom_qid.is_some()
                    && crate::luna::composer_input::handle_luna_question_input(self, event, cx)
                {
                    return;
                }
                crate::luna::composer_input::handle_luna_input(self, event, cx);
                self.reset_composer_blink(cx);
            }
            _ => {}
        }
    }
}
