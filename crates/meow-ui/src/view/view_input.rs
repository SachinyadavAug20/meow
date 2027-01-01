use crate::focus_stack::{DialogKind, UiLayer};
use crate::view::EditorView;
use crate::view::view_input_vim;
use gpui::{Context, KeyDownEvent, Window};
use meow_core::Mode;

impl EditorView {
    /// Handle key down on the editor canvas, routing strictly by `focus_stack.top()`.
    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        self.reconcile_focus_stack();

        // --- F1: searchable keybindings reference sheet ---
        if event.keystroke.key.as_str() == "f1"
            && !crate::view::view_inline_edit::is_text_input_modal_open(self)
            && !self.session.is_dialog_open()
        {
            crate::overlays::overlays_keybindings::open_keybindings_sheet(self, cx);
            self.reconcile_focus_stack();
            return;
        }

        // `Esc` dismisses the System Health modal.
        if event.keystroke.key.as_str() == "escape" && self.health_open {
            self.health_open = false;
            cx.notify();
            return;
        }

        // --- Ctrl+K inline quick-edit bar (toggle) ---
        if crate::view::view_inline_edit::maybe_toggle_inline_edit(self, cx, &event.keystroke) {
            self.reconcile_focus_stack();
            return;
        }

        let top = self.focus_stack.top();
        match top {
            UiLayer::InlineEdit => {
                let _ = crate::view::view_inline_edit::handle_inline_edit_key(self, event, cx);
            }
            UiLayer::Dialog(DialogKind::UnsavedChanges) => {
                let _ = self.handle_confirm_dialog_key(event, cx);
            }
            UiLayer::Dialog(DialogKind::SaveAs) => {
                let _ = self.handle_save_as_keystroke(&event.keystroke, cx);
            }
            UiLayer::Dialog(DialogKind::LspRename) => {
                self.handle_rename_dialog_key(event, cx);
            }
            UiLayer::Dialog(DialogKind::DeleteConfirm) => {
                let key = event.keystroke.key.as_str();
                match key {
                    "escape" => {
                        self.explorer_panel.delete_confirm = None;
                        self.git_sidebar.discard_confirm = None;
                        self.focus_stack.pop();
                        cx.notify();
                    }
                    "enter" => {
                        if self.explorer_panel.delete_confirm.is_some() {
                            self.execute_delete_confirm(cx);
                        } else if self.git_sidebar.discard_confirm.is_some() {
                            self.confirm_discard(cx);
                        }
                    }
                    _ => {}
                }
            }
            UiLayer::Modal(kind) => {
                self.handle_modal_layer_key(kind, event, window, cx);
            }
            UiLayer::LunaMention
            | UiLayer::LunaSettings
            | UiLayer::LunaHistory
            | UiLayer::LunaSkillsSearch
            | UiLayer::LunaChat => {
                self.handle_luna_layer_key(top, event, window, cx);
            }
            UiLayer::FindReplace => {
                if event.keystroke.key.as_str() == "escape" {
                    self.pop_top_focus_layer(cx);
                } else if !self.handle_find_replace_key(event, cx) {
                    let _ = self.handle_pane_escape_chords(&event.keystroke, cx);
                }
            }
            UiLayer::GitCommit => {
                if !self.handle_pane_escape_chords(&event.keystroke, cx) {
                    if event.keystroke.key.as_str() == "escape" {
                        self.pop_top_focus_layer(cx);
                    } else {
                        let _ = self.handle_git_commit_input(&event.keystroke, cx);
                    }
                }
            }
            UiLayer::CommandRunner => {
                if !self.handle_pane_escape_chords(&event.keystroke, cx) {
                    if event.keystroke.key.as_str() == "escape" {
                        self.pop_top_focus_layer(cx);
                    } else {
                        let _ =
                            crate::runner_commands::handle_runner_input(self, &event.keystroke, cx);
                    }
                }
            }
            UiLayer::ProblemsDrawer => {
                let key = event.keystroke.key.as_str();
                if key == "escape" {
                    self.pop_top_focus_layer(cx);
                } else if !self.handle_problems_filter_key(&event.keystroke, cx) {
                    let _ = self.handle_global_chords(&event.keystroke, window, cx);
                }
            }
            UiLayer::Explorer => {
                let has_prompt = self
                    .session
                    .explorer
                    .as_ref()
                    .is_some_and(|e| e.prompt.is_some());
                if has_prompt {
                    if !self.handle_explorer_prompt_key(event, cx) {
                        let _ = self.handle_global_chords(&event.keystroke, window, cx);
                    }
                } else if !self.handle_global_chords(&event.keystroke, window, cx) {
                    self.handle_explorer_key(&event.keystroke, cx);
                }
            }
            UiLayer::TabContextMenu => {
                if event.keystroke.key.as_str() == "escape" {
                    self.tab_context_menu = None;
                    self.focus_stack.remove(UiLayer::TabContextMenu);
                } else {
                    let _ = self.handle_global_chords(&event.keystroke, window, cx);
                }
            }
            UiLayer::Editor | UiLayer::SplitSecondary => {
                if self.session.workspace.search_panel_open {
                    let _ = self.handle_search_key(&event.keystroke, window, cx);
                } else {
                    self.handle_editor_layer_key(top == UiLayer::SplitSecondary, event, window, cx);
                }
            }
        }

        self.reconcile_focus_stack();
        cx.notify();
    }

    fn handle_editor_layer_key(
        &mut self,
        is_secondary: bool,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.outline_filter_focused {
            let key = event.keystroke.key.as_str();
            if key == "escape" {
                self.outline_filter_focused = false;
                self.outline_filter.clear();
            } else if key == "enter" {
                self.outline_filter_focused = false;
            } else if key == "backspace" {
                self.outline_filter.pop();
            } else if !event.keystroke.modifiers.control && !event.keystroke.modifiers.alt {
                let text = event
                    .keystroke
                    .key_char
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or_else(|| (key == "space").then_some(" "))
                    .or_else(|| (key.chars().count() == 1).then_some(key));
                if let Some(t) = text {
                    for c in t.chars().filter(|c| !c.is_control()) {
                        self.outline_filter.push(c);
                    }
                }
            }
            cx.notify();
            return;
        }
        if crate::project_search_ui::keys::handle_global_search_chords(self, &event.keystroke, cx) {
            return;
        }
        if self.handle_global_chords(&event.keystroke, window, cx) {
            return;
        }
        if self.handle_editing_keys(&event.keystroke, cx) {
            return;
        }
        if self.session.workspace.home_screen
            && !matches!(self.session.vim.mode, Mode::Command | Mode::Search { .. })
        {
            self.handle_home_key(&event.keystroke, window, cx);
            window.focus(&self.focus_handle);
            return;
        }
        if self.handle_custom_keymaps(&event.keystroke, cx) {
            return;
        }
        if self.handle_normal_mode_overlay_keys(&event.keystroke, window, cx) {
            return;
        }
        if self.session.vim.mode == Mode::Normal
            && crate::view::view_nav_history::handle_mark_key(
                self,
                event.keystroke.key.as_str(),
                cx,
            )
        {
            return;
        }
        if is_secondary {
            self.handle_secondary_vim_key(event, window, cx);
        } else {
            view_input_vim::handle_vim_engine_key(self, event, window, cx);
        }
    }

    /// Handle keyboard input for the Skills tab search field.
    pub(crate) fn handle_skills_search_key(
        &mut self,
        event: &gpui::KeyDownEvent,
        cx: &mut gpui::Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();

        if key == "escape" {
            self.pop_top_focus_layer(cx);
            return;
        }
        if key == "backspace" {
            self.luna_ui.skills_search.pop();
            cx.notify();
            return;
        }
        if !keystroke.modifiers.control && !keystroke.modifiers.alt {
            let text = keystroke
                .key_char
                .as_deref()
                .filter(|s| !s.is_empty())
                .or_else(|| (key == "space").then_some(" "))
                .or_else(|| (key.chars().count() == 1).then_some(key));
            if let Some(t) = text {
                let mut changed = false;
                for c in t.chars().filter(|c| !c.is_control()) {
                    self.luna_ui.skills_search.push(c);
                    changed = true;
                }
                if changed {
                    cx.notify();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Caret regression guard: modal_shell.rs must not contain the fake pipe
    /// cursor formatting `format!("{} |", ...)`.
    #[test]
    fn query_text_div_has_no_fake_pipe_cursor() {
        let source = include_str!("../modal_shell.rs");
        assert!(
            !source.contains("format!(\"{} |\""),
            "modal_shell.rs must not contain fake pipe cursor formatting in code"
        );
    }
}
