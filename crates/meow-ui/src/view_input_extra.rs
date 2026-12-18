//! Extra EditorView input handling — Quick Open prefix resolution and
//! git-status refresh. Kept separate so `view_input.rs` stays under 300 LOC.

use crate::{luna, view::EditorView, view_bottom_panel, view_editing};
use gpui::{Context, Keystroke, Window};
use meow_core::{KeyInput, Mode};

impl EditorView {
    /// Quick Open prefix handling (FilePicker mode).
    ///
    /// Ctrl+P opens Quick Open (file finder). Typing `>` switches to the
    /// Command Palette; typing `:N` jumps to line N. These are resolved on
    /// Enter so that regular file picking still works for plain queries.
    pub(crate) fn handle_quick_open_prefix(
        &mut self,
        window: &mut Window,
        event: &gpui::KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.session.vim.mode != Mode::FilePicker {
            return false;
        }
        let Some(key_input) = crate::keymap::to_key_input(event) else {
            return false;
        };
        let KeyInput::Enter = key_input.to_core_key() else {
            return false;
        };
        let buf = self.session.vim.command_buf.clone();
        if let Some(rest) = buf.strip_prefix('>') {
            // `>cmd` → open Command Palette with the filter pre-filled.
            self.session.vim.mode = Mode::Normal;
            self.palette_set_filter(rest.trim().to_string(), cx);
            self.palette_open(cx);
            cx.notify();
            window.focus(&self.focus_handle);
            return true;
        } else if let Some(rest) = buf.strip_prefix(':') {
            // `:N` → jump to line N.
            self.session.vim.mode = Mode::Normal;
            if let Ok(line) = rest.trim().parse::<usize>() {
                self.goto_line(line, cx);
            }
            cx.notify();
            window.focus(&self.focus_handle);
            return true;
        }
        false
    }

    /// Refresh the async git-status cache for the current workspace root.
    pub(crate) fn refresh_git_status(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let status = cx
                .background_executor()
                .spawn(async move { meow_engine::git_status::GitStatus::refresh(&root) })
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    view.git_status = status;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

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
        // Ctrl+f -> toggle Explorer sidebar (1-press toggle).
        if keystroke.key == "f" && ctrl {
            self.toggle_sidebar(cx);
            return true;
        }
        // Ctrl+j -> toggle bottom console/tasks drawer.
        if keystroke.key == "j" && ctrl {
            view_bottom_panel::toggle_bottom_panel(self, cx);
            return true;
        }
        // Ctrl+l -> toggle the Luna AI dock.
        if keystroke.key == "l" && ctrl {
            luna::toggle_luna(self);
            cx.notify();
            return true;
        }
        // Ctrl+Tab / Ctrl+Shift+Tab -> next/prev tab.
        if keystroke.key == "tab" && ctrl {
            if keystroke.modifiers.shift {
                self.session.workspace.prev_buffer();
            } else {
                self.session.workspace.next_buffer();
            }
            self.sync_preview_state(cx);
            view_editing::sync_cursor_view(self, window);
            cx.notify();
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
                    self.close_buffer(cx);
                    return true;
                }
                "q" => {
                    // Never silently discard unsaved work. If any buffer is
                    // dirty, refuse to quit and show a clear message.
                    if let Some(dirty_buf) = self.session.workspace.buffers.iter().find(|b| b.dirty)
                    {
                        self.session.workspace.set_status(format!(
                            "Unsaved changes in {} — save with :w or force quit with :qa!",
                            dirty_buf.title()
                        ));
                        return true;
                    }
                    cx.quit();
                    return true;
                }
                "t" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+T -> reopen closed tab.
                    self.reopen_closed_tab(cx);
                    return true;
                }
                "/" => {
                    // Ctrl+/ -> toggle line comment for the current line(s).
                    self.toggle_line_comment(cx);
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    /// Check custom keymap bindings (.meow/keymaps.toml) before dispatching to
    /// the vim engine. Returns `true` if a custom command was matched and run.
    pub(crate) fn handle_custom_keymaps(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        // Check custom bindings before dispatching to the vim engine.
        let key_str = keystroke.key.as_str();
        let key_char = keystroke.key_char.as_deref().unwrap_or(key_str);
        let vim_mode = self.session.vim.mode;
        let mode_str = match vim_mode {
            Mode::Normal => "normal",
            Mode::Insert => "insert",
            Mode::Visual | Mode::VisualLine => "visual",
            Mode::Replace => "replace",
            Mode::Command => "command",
            Mode::Search { .. } => "command",
            Mode::FilePicker => "picker",
            Mode::FileExplorer => "explorer",
            Mode::LiveGrep => "grep",
        };
        if self.session.workspace.home_screen || self.theme_picker_open || self.palette_open {
            return false;
        }
        let Some(cmd) = self
            .custom_keymaps
            .iter()
            .find(|km| km.mode == mode_str && (km.keys == key_str || km.keys == key_char))
        else {
            return false;
        };
        let command = cmd.command.clone();
        self.execute_custom_command(&command, cx);
        cx.notify();
        true
    }

    /// Handle Fuzzy Finder / Quick Open navigation.
    ///
    /// Consumes ONLY navigation keys: `↑`/`↓`, `PageUp`/`PageDown`, and
    /// `Ctrl+J/K/N/P/D/U` (checked via `modifiers.control`). Bare `j`, `k`
    /// and `G` are deliberately NOT consumed so filenames like `keymap.rs`,
    /// `Cargo.lock` or `json` stay typeable. All other keys return `false`
    /// so the engine handles them via
    /// [`meow_engine::session::EditorSession::handle_key`].
    ///
    /// The picker renders at most 14 rows, so the selection is clamped to
    /// `0..=13` to match the engine's clamp in `handle_file_picker_key`.
    pub(crate) fn handle_file_picker_nav(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        let ctrl = keystroke.modifiers.control;
        let sel = &mut self.session.vim.file_picker_selected;
        let consumed = match key {
            "down" => {
                *sel = (*sel + 1).min(13);
                true
            }
            "up" => {
                *sel = sel.saturating_sub(1);
                true
            }
            "pagedown" => {
                *sel = (*sel + 7).min(13);
                true
            }
            "pageup" => {
                *sel = sel.saturating_sub(7);
                true
            }
            "j" | "n" if ctrl => {
                *sel = (*sel + 1).min(13);
                true
            }
            "k" | "p" if ctrl => {
                *sel = sel.saturating_sub(1);
                true
            }
            "d" if ctrl => {
                *sel = (*sel + 7).min(13);
                true
            }
            "u" if ctrl => {
                *sel = sel.saturating_sub(7);
                true
            }
            _ => false,
        };
        if consumed {
            self.file_picker_scroll_handle.scroll_to_item(*sel);
            cx.notify();
        }
        consumed
    }
}
