//! Custom keymap handling and file picker navigation.
//! Kept separate so `view_input_extra.rs` stays under 300 LOC.

use crate::keymap;
use crate::overlays::overlays_git_hunk::close_git_hunk_popover;
use crate::view::EditorView;
use crate::view::view_editing;
use gpui::{Context, Keystroke, Window};
use meow_core::{KeyInput, Mode, Position};

impl EditorView {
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
            meow_core::Mode::Normal => "normal",
            meow_core::Mode::Insert => "insert",
            meow_core::Mode::Visual | meow_core::Mode::VisualLine => "visual",
            meow_core::Mode::Replace => "replace",
            meow_core::Mode::Command => "command",
            meow_core::Mode::Search { .. } => "command",
            meow_core::Mode::FilePicker => "picker",
            meow_core::Mode::FileExplorer => "explorer",
            meow_core::Mode::LiveGrep => "grep",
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

    /// Jump the cursor to the next git hunk (skipping contiguous lines within
    /// the same hunk) and scroll it into view. Shows a brief status message.
    pub(crate) fn goto_next_git_hunk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.goto_git_hunk(window, cx, true);
    }

    /// Jump the cursor to the previous git hunk and scroll it into view.
    pub(crate) fn goto_prev_git_hunk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.goto_git_hunk(window, cx, false);
    }

    fn goto_git_hunk(&mut self, window: &mut Window, cx: &mut Context<Self>, next: bool) {
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            self.session
                .workspace
                .set_status("No buffer open".to_string());
            cx.notify();
            return;
        };
        let Some(path) = buf.path.as_deref() else {
            self.session
                .workspace
                .set_status("No file path".to_string());
            cx.notify();
            return;
        };
        let changes = self.git_gutter.git_changes.get(path).cloned();
        let Some(changes) = changes else {
            self.session
                .workspace
                .set_status("No Git changes".to_string());
            cx.notify();
            return;
        };
        let current = buf.cursor_position().line;
        let target = if next {
            meow_engine::git_gutter::next_hunk_line(&changes, current)
        } else {
            meow_engine::git_gutter::prev_hunk_line(&changes, current)
        };
        let Some(target) = target else {
            self.session
                .workspace
                .set_status("No Git changes".to_string());
            cx.notify();
            return;
        };
        buf.set_cursor_position(Position {
            line: target,
            col: 0,
        });
        self.session.workspace.scroll_top = target.saturating_sub(2);
        view_editing::sync_cursor_view(self, window);
        self.session.workspace.set_status(if next {
            format!("Next Git hunk (Ln {})", target + 1)
        } else {
            format!("Prev Git hunk (Ln {})", target + 1)
        });
        cx.notify();
    }

    /// Handle Normal-mode overlay keys: active-preview handling, clipboard
    /// sync on paste, and `]c`/`[c` git-hunk navigation.
    pub(crate) fn handle_normal_mode_overlay_keys(
        &mut self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // --- Step 6: Active Preview — ONLY when no modal/prompt/search/command bar ---
        if self.session.vim.mode == Mode::Normal
            && !crate::view::view_inline_edit::is_text_input_modal_open(self)
            && self.is_preview_active()
            && self.handle_preview_keys(keystroke, cx)
        {
            return true;
        }
        // --- Clipboard sync: before a paste ---
        if self.should_read_clipboard_on_paste(keystroke)
            && let Some(item) = cx.read_from_clipboard()
            && let Some(text) = item.text()
            && self.last_clipboard_write.as_ref() != Some(&text)
        {
            self.session.vim.external_paste_text = Some(text);
        }
        // --- Esc closes the git hunk popover ---
        if keystroke.key.as_str() == "escape" && self.git_hunk_popover_open {
            close_git_hunk_popover(self);
            cx.notify();
            return true;
        }
        // --- Git hunk navigation: ]c / [c ---
        if self.handle_git_hunk_keys(keystroke, window, cx) {
            return true;
        }
        // --- `g`-pending: gb (git blame) / gp (hunk popover) ---
        // Intercepted here so the vim engine's `g_pending` never sees `b`/`p`.
        if self.handle_g_pending_keys(keystroke, window, cx) {
            return true;
        }
        // Vim `z` pending: fold commands (za/zc/zo/zM/zR) handled here,
        // scroll commands (zz/zt/zb) fall through to the vim engine.
        self.handle_z_pending(keystroke, cx)
    }

    /// Handle Vim `z` fold commands in Normal mode:
    /// `za` toggle, `zc` close, `zo` open, `zM` close all, `zR` open all.
    ///
    /// Caller must first check `self.session.vim.pending == PendingKey::Z`.
    /// Returns `true` if a fold command was consumed.
    pub(crate) fn handle_git_hunk_keys(
        &mut self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key_str = keystroke.key.as_str();
        if self.session.vim.mode != Mode::Normal || key_str != "c" {
            return false;
        }
        let pending = self.session.vim.pending;
        let is_next = matches!(pending, meow_engine::vim::PendingKey::RBracket);
        let is_prev = matches!(pending, meow_engine::vim::PendingKey::LBracket);
        if !is_next && !is_prev {
            return false;
        }
        self.session.vim.pending = meow_engine::vim::PendingKey::None;
        if is_next {
            self.goto_next_git_hunk(window, cx);
        } else {
            self.goto_prev_git_hunk(window, cx);
        }
        true
    }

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
        let Some(key_input) = keymap::to_key_input(event) else {
            return false;
        };
        let Some(KeyInput::Enter) = key_input.to_core_key() else {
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
            // `:N` → jump to line N. Record a jump so Ctrl+o returns.
            // `:sort` → sort the current line range lexicographically.
            let trimmed = rest.trim();
            self.session.vim.mode = Mode::Normal;
            if trimmed == "sort" {
                self.sort_selection_lines(cx);
            } else if let Ok(line) = trimmed.parse::<usize>() {
                if let Some(buf) = self.session.workspace.active_buffer()
                    && let Some(path) = buf.path.clone()
                {
                    crate::view::view_nav_history::push_jump(self, &path, buf.cursor_position());
                }
                self.goto_line(line, cx);
            }
            cx.notify();
            window.focus(&self.focus_handle);
            return true;
        }
        false
    }
}
