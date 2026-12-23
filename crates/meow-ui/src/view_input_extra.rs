//! Extra EditorView input handling — Quick Open prefix resolution and
//! git-status refresh. Kept separate so `view_input.rs` stays under 300 LOC.

use crate::{
    luna, runner_state::BottomDrawerTab, split_state::SplitPane, view::EditorView, view_editing,
};
use gpui::{Context, Window};
use meow_engine::session_quit::QuitOutcome;

impl EditorView {
    /// Quick Open prefix handling (FilePicker mode).
    ///
    /// Ctrl+P opens Quick Open (file finder). Typing `>` switches to the
    /// Command Palette; typing `:N` jumps to line N. These are resolved on
    /// Global chords that work everywhere (font zoom, Ctrl+p/f/g/j/l/Tab,
    /// Alt+1..9, Ctrl+w/q/t//, image zoom). Returns `true` if the key was
    /// consumed.
    pub(crate) fn handle_global_chords(
        &mut self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;
        // Font zoom (Ctrl++/-/0).
        if ctrl && self.handle_font_zoom(keystroke, cx) {
            return true;
        }
        // Ctrl+p -> Quick Open (`>` switches, `:N` jumps to line N).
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
        // Ctrl+Shift+V -> toggle preview mode for Markdown / SVG buffer.
        if keystroke.key == "v" && ctrl && keystroke.modifiers.shift {
            self.cycle_preview_mode(cx);
            return true;
        }
        // Ctrl+g -> Go to Line (opens Quick Open pre-filled with `:`).
        if keystroke.key == "g" && ctrl {
            self.session.workspace.home_screen = false;
            self.session.vim.mode = meow_core::Mode::FilePicker;
            self.session.vim.command_buf = ":".to_string();
            cx.notify();
            return true;
        }
        // Ctrl+Shift+O -> Go to Symbol in File (bottom Command Sheet).
        if keystroke.key == "o" && ctrl && keystroke.modifiers.shift {
            if let Some(buf) = self.session.workspace.active_buffer()
                && let Some(path) = buf.path.clone()
            {
                crate::view_nav_history::push_jump(self, &path, buf.cursor_position());
            }
            self.symbol_picker.open = true;
            self.symbol_picker.query.clear();
            self.symbol_picker.selected = 0;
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
        // Ctrl+` -> toggle the Command Runner drawer.
        if keystroke.key == "`" && ctrl {
            self.runner.open = !self.runner.open;
            cx.notify();
            return true;
        }
        // Ctrl+\ -> toggle the vertical split editor (Ctrl+\) side-by-side pane.
        if keystroke.key == "\\" && ctrl {
            let current_idx = self.session.workspace.active_buffer;
            let buffer_count = self.session.workspace.buffers.len();
            self.split.toggle(current_idx, buffer_count);
            cx.notify();
            return true;
        }
        // Ctrl+Shift+M -> toggle the bottom drawer onto the Problems tab.
        if keystroke.key == "m" && ctrl && keystroke.modifiers.shift {
            self.runner.open = true;
            self.runner.tab = BottomDrawerTab::Problems;
            cx.notify();
            return true;
        }
        // Ctrl+Shift+R -> open the Recent Workspaces switcher sheet.
        if keystroke.key == "r" && ctrl && keystroke.modifiers.shift {
            self.open_recent_picker(cx);
            return true;
        }
        // Ctrl+T -> open the Workspace-Wide Symbol Search sheet.
        if keystroke.key == "t" && ctrl {
            self.open_ws_symbol_picker(cx);
            return true;
        }
        // Ctrl+Shift+B -> open the Git branch switcher sheet.
        if keystroke.key == "b" && ctrl && keystroke.modifiers.shift {
            self.open_branch_picker(cx);
            return true;
        }
        // Ctrl+Shift+G -> toggle the Source Control sidebar.
        if keystroke.key == "g" && ctrl && keystroke.modifiers.shift {
            self.git_sidebar.open = !self.git_sidebar.open;
            if self.git_sidebar.open {
                self.refresh_git_snapshot(cx);
            }
            cx.notify();
            return true;
        }
        // Ctrl+Shift+H -> open Live Grep with Replace mode (Ctrl+Shift+H).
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
        // Ctrl+f -> toggle Explorer sidebar (1-press toggle).
        if keystroke.key == "f" && ctrl {
            self.toggle_sidebar(cx);
            return true;
        }
        // Ctrl+l -> toggle the Luna AI dock.
        if keystroke.key == "l" && ctrl {
            luna::toggle_luna(self);
            cx.notify();
            return true;
        }
        // Ctrl+o / Ctrl+i -> jump list back / forward.
        if keystroke.key == "o" && ctrl && crate::view_nav_history::jump_back(self, cx) {
            return true;
        }
        if keystroke.key == "i" && ctrl && crate::view_nav_history::jump_forward(self, cx) {
            return true;
        }
        // Ctrl+Tab / Ctrl+Shift+Tab -> next/prev tab (wraps cleanly).
        if keystroke.key == "tab" && ctrl {
            if keystroke.modifiers.shift {
                self.cycle_tab(-1, cx);
            } else {
                self.cycle_tab(1, cx);
            }
            view_editing::sync_cursor_view(self, window);
            return true;
        }
        // Alt+1..9 -> switch tab 1..9.
        if keystroke.modifiers.alt
            && let Some(key_char) = keystroke.key_char.as_deref()
            && key_char.len() == 1
            && key_char
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit() && c != '0')
        {
            let idx = key_char.chars().next().unwrap().to_digit(10).unwrap() as usize - 1;
            if idx < self.session.workspace.buffers.len() {
                self.session.workspace.active_buffer = idx;
                self.session.workspace.home_screen = false;
                self.sync_preview_state(cx);
                view_editing::sync_cursor_view(self, window);
            }
            cx.notify();
            return true;
        }
        // Ctrl+w / Ctrl+q -> close tab / quit cleanly.
        if ctrl {
            match keystroke.key.as_str() {
                "w" => {
                    // Ctrl+W in Normal mode with a split active switches the
                    // focused pane (Left <-> Right). Otherwise it closes the
                    // tab, preserving existing behavior.
                    if self.split.enabled
                        && matches!(self.session.vim.mode, meow_core::Mode::Normal)
                    {
                        match self.split.active_pane {
                            SplitPane::Left => self.split.focus_right(),
                            SplitPane::Right => self.split.focus_left(),
                        }
                        cx.notify();
                        return true;
                    }
                    self.close_buffer(cx);
                    return true;
                }
                "q" => {
                    // Ctrl+Q → :qa behavior: quit all tabs, refusing if any are dirty.
                    match self.session.resolve_quit_all(false) {
                        QuitOutcome::ExitApp => cx.quit(),
                        QuitOutcome::Ignore => {}
                        _ => {}
                    }
                    return true;
                }
                "s" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+S → Save As dialog.
                    if let Some(buf) = self.session.workspace.active_buffer() {
                        let input = buf
                            .path
                            .as_ref()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let cursor = input.chars().count();
                        self.session.dialog_state.dialog =
                            Some(meow_engine::session_dialog::ConfirmDialog::SaveAs {
                                buffer_id: buf.id,
                                input,
                                cursor,
                                error: None,
                                after_save: None,
                            });
                        cx.notify();
                        return true;
                    }
                }
                "s" => {
                    // Ctrl+S → save. Untitled buffer opens Save-As dialog.
                    if let Some(buf) = self.session.workspace.active_buffer() {
                        if buf.path.is_none() {
                            self.session.dialog_state.dialog =
                                Some(meow_engine::session_dialog::ConfirmDialog::SaveAs {
                                    buffer_id: buf.id,
                                    input: String::new(),
                                    cursor: 0,
                                    error: None,
                                    after_save: None,
                                });
                            cx.notify();
                            return true;
                        }
                        if let Some(buf) = self.session.workspace.active_buffer_mut() {
                            // Save hygiene: trim trailing whitespace on manual
                            // save when enabled and the language isn't
                            // Markdown (two trailing spaces = hard line break).
                            if self.trim_trailing_whitespace
                                && buf.language != meow_core::Language::Markdown
                            {
                                buf.trim_trailing_whitespace();
                            }
                            let _ = buf.save();
                        }
                        self.session.workspace.set_status("Saved".to_string());
                        self.session.workspace.build_file_tree();
                    }
                    return true;
                }
                "t" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+T -> reopen closed tab.
                    self.reopen_closed_tab(cx);
                    return true;
                }
                "f11" => {
                    // F11 -> toggle Zen Mode.
                    self.toggle_zen_mode(cx);
                    return true;
                }
                "/" => {
                    // Ctrl+/ -> toggle line comment for the current line(s).
                    crate::view_comments::toggle_line_comment(self, cx);
                    return true;
                }
                "h" => {
                    // Ctrl+H -> toggle Find & Replace overlay.
                    self.find_replace_open = !self.find_replace_open;
                    if self.find_replace_open {
                        let buf = self.session.workspace.active_buffer();
                        if let Some(buf) = buf {
                            self.find_replace.find_all(buf);
                        }
                    }
                    cx.notify();
                    return true;
                }
                _ => {}
            }
        }
        false
    }
}
