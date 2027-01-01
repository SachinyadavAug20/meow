use crate::{focus_stack::UiLayer, view::EditorView};
use gpui::{Context, Keystroke, Window};
impl EditorView {
    pub(crate) fn handle_global_chords(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.handle_font_zoom_chords(keystroke, cx)
            || self.handle_quick_open_chords(keystroke, cx)
            || self.handle_toggle_chords(keystroke, cx)
            || self.handle_git_chords(keystroke, cx)
            || self.handle_nav_chords(keystroke, window, cx)
            || self.handle_file_chords(keystroke, cx)
    }
    pub(crate) fn handle_pane_escape_chords(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        let shift = keystroke.modifiers.shift;
        if keystroke.key == "f11" {
            self.toggle_zen_mode(cx);
            return true;
        }
        if !ctrl || keystroke.modifiers.alt {
            return false;
        }
        match keystroke.key.as_str() {
            "l" if !shift => {
                crate::luna::toggle_luna(self);
                cx.notify();
                true
            }
            "`" if !shift => {
                self.runner.open = !self.runner.open;
                if self.runner.open {
                    self.focus_command_runner(cx);
                } else {
                    self.runner.focused_input = false;
                    self.focus_editor_pane();
                }
                cx.notify();
                true
            }
            "g" if shift => {
                self.git_sidebar.open = !self.git_sidebar.open;
                if self.git_sidebar.open {
                    self.session.workspace.sidebar_open = false;
                    self.session.workspace.outline_open = false;
                    self.focus_git_commit(cx);
                    self.refresh_git_snapshot(cx);
                } else {
                    self.focus_editor_pane();
                }
                cx.notify();
                true
            }
            "p" => {
                if shift {
                    self.palette_open(cx);
                } else {
                    self.open_file_picker(cx);
                }
                true
            }
            "r" => {
                self.open_recent_projects_picker(cx);
                true
            }
            "q" if !shift => {
                if matches!(
                    self.session.resolve_quit_all(false),
                    meow_engine::session_quit::QuitOutcome::ExitApp
                ) {
                    cx.quit();
                }
                true
            }
            _ => false,
        }
    }
    pub(crate) fn handle_font_zoom_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        keystroke.modifiers.control && self.handle_font_zoom(keystroke, cx)
    }
    pub(crate) fn handle_quick_open_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        if keystroke.key == "p" && ctrl {
            if keystroke.modifiers.shift {
                self.palette_open(cx);
            } else {
                self.session.workspace.home_screen = false;
                self.session.vim.mode = meow_core::Mode::FilePicker;
                self.session.vim.command_buf.clear();
                cx.notify();
            }
            return true;
        }
        if keystroke.key == "g" && ctrl && !keystroke.modifiers.shift {
            self.session.workspace.home_screen = false;
            self.open_goto_line(cx);
            return true;
        }
        if keystroke.key == "o" && ctrl && keystroke.modifiers.shift {
            if let Some(buf) = self.session.workspace.active_buffer()
                && let Some(path) = buf.path.clone()
            {
                crate::view::view_nav_history::push_jump(self, &path, buf.cursor_position());
            }
            self.close_all_modals();
            self.symbol_picker.open = true;
            self.symbol_picker.query.clear();
            self.symbol_picker.selected = 0;
            self.focus_stack
                .push(UiLayer::Modal(crate::focus_stack::ModalKind::Symbols));
            self.symbol_picker.items = self
                .get_buffer()
                .map(|buf| {
                    let text: String = (0..buf.line_count())
                        .filter_map(|l| buf.line_str(l))
                        .collect::<Vec<_>>()
                        .join("\n");
                    meow_core::symbols::extract_symbols(&text, buf.language)
                })
                .unwrap_or_default();
            cx.notify();
            return true;
        }
        false
    }
    pub(crate) fn handle_toggle_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        if keystroke.key == "`" && ctrl {
            self.runner.open = !self.runner.open;
            if self.runner.open {
                self.focus_command_runner(cx);
            } else {
                self.runner.focused_input = false;
                self.focus_editor_pane();
            }
            cx.notify();
            return true;
        }
        if keystroke.key == "j" && ctrl {
            if self.runner.open {
                self.runner.open = false;
                self.runner.focused_input = false;
                self.focus_editor_pane();
            } else {
                self.runner.open = true;
                self.focus_command_runner(cx);
            }
            cx.notify();
            return true;
        }
        if keystroke.key == "\\" && ctrl {
            let current_idx = self.session.workspace.active_buffer;
            let buffer_count = self.session.workspace.buffers.len();
            self.split.toggle(current_idx, buffer_count);
            if !self.split.enabled {
                self.focus_editor_pane();
            }
            cx.notify();
            return true;
        }
        if keystroke.key == "b" && ctrl {
            self.session.workspace.sidebar_open = !self.session.workspace.sidebar_open;
            if self.session.workspace.sidebar_open {
                self.session.workspace.outline_open = false;
            }
            cx.notify();
            return true;
        }
        if keystroke.key == "m" && ctrl && keystroke.modifiers.shift {
            self.toggle_problems_drawer(cx);
            return true;
        }
        if keystroke.key == "r" && ctrl && keystroke.modifiers.shift {
            self.open_recent_picker(cx);
            return true;
        }
        if keystroke.key == "t" && ctrl {
            self.open_ws_symbol_picker(cx);
            return true;
        }
        if keystroke.key == "f" && ctrl {
            self.toggle_sidebar(cx);
            return true;
        }
        if keystroke.key == "l" && ctrl {
            crate::luna::toggle_luna(self);
            cx.notify();
            return true;
        }
        if keystroke.key == "v" && ctrl && keystroke.modifiers.shift {
            self.cycle_preview_mode(cx);
            return true;
        }
        if keystroke.modifiers.alt && keystroke.key == "r" {
            self.rulers = match self.rulers.as_slice() {
                [] => vec![80],
                [80] => vec![100],
                [100] => vec![120],
                [120] => vec![],
                _ => vec![100],
            };
            cx.notify();
            return true;
        }
        if keystroke.modifiers.alt && keystroke.key == "z" {
            self.session.workspace.wrap = !self.session.workspace.wrap;
            cx.notify();
            return true;
        }
        if keystroke.modifiers.alt && keystroke.key == "g" {
            self.open_goto_line(cx);
            return true;
        }
        if keystroke.modifiers.alt && !keystroke.modifiers.control && keystroke.key == "o" {
            self.toggle_outline(cx);
            return true;
        }
        // `Ctrl+Alt+N`: open a new untitled scratch buffer.
        if keystroke.modifiers.control && keystroke.modifiers.alt && keystroke.key == "n" {
            self.new_scratch(cx);
            return true;
        }
        false
    }
    pub(crate) fn handle_git_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        if keystroke.key == "b" && ctrl && keystroke.modifiers.shift {
            self.open_branch_picker(cx);
            return true;
        }
        if keystroke.key == "g" && ctrl && keystroke.modifiers.shift {
            self.git_sidebar.open = !self.git_sidebar.open;
            if self.git_sidebar.open {
                self.session.workspace.sidebar_open = false;
                self.session.workspace.outline_open = false;
                self.focus_git_commit(cx);
                self.refresh_git_snapshot(cx);
            } else {
                self.focus_editor_pane();
            }
            cx.notify();
            return true;
        }
        if keystroke.key == "h" && ctrl && keystroke.modifiers.shift {
            self.session.workspace.home_screen = false;
            self.session.vim.mode = meow_core::Mode::LiveGrep;
            self.grep_replace_open = true;
            self.grep_replace_focused = true;
            self.grep_replace_query.clear();
            if self.session.grep.is_none() {
                let root_dir = self
                    .session
                    .workspace
                    .root_dir
                    .as_deref()
                    .unwrap_or(std::path::Path::new(""));
                self.session.grep = Some(meow_engine::grep::LiveGrep::new(root_dir));
            }
            cx.notify();
            return true;
        }
        false
    }
}
