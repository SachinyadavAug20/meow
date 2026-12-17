//! Extra EditorView input handling — Quick Open prefix resolution and
//! git-status refresh. Kept separate so `view_input.rs` stays under 300 LOC.

use crate::keymap::to_key_input;
use crate::view::EditorView;
use gpui::{Context, KeyDownEvent, Keystroke, Window};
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

    /// Theme Picker modal input (takes priority when open). Returns `true` if
    /// the key was consumed.
    pub(crate) fn handle_theme_picker_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.theme_picker_open {
            return false;
        }
        let key = to_key_input(event).map(|k| k.to_core_key());
        let Some(key) = key else {
            return false;
        };
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.theme_picker_cancel(cx);
                window.focus(&self.focus_handle);
                true
            }
            KeyInput::Enter => {
                self.theme_picker_commit(cx);
                window.focus(&self.focus_handle);
                true
            }
            KeyInput::Char('j') | KeyInput::Down => {
                self.theme_picker_move(1, cx);
                true
            }
            KeyInput::Char('k') | KeyInput::Up => {
                self.theme_picker_move(-1, cx);
                true
            }
            KeyInput::Char(c) if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' => {
                self.theme_picker_filter.push(c);
                let filter = self.theme_picker_filter.clone();
                self.theme_picker_set_filter(filter, cx);
                true
            }
            KeyInput::Backspace => {
                self.theme_picker_filter.pop();
                let filter = self.theme_picker_filter.clone();
                self.theme_picker_set_filter(filter, cx);
                true
            }
            _ => false,
        }
    }

    /// Handle font zoom (Ctrl++/-/0). Returns `true` if the key was consumed.
    pub(crate) fn handle_font_zoom(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        match keystroke.key.as_str() {
            "=" | "plus" => {
                self.set_font_size(self.font_size + 1.0, cx);
                true
            }
            "minus" => {
                self.set_font_size(self.font_size - 1.0, cx);
                true
            }
            "0" => {
                self.set_font_size(14.0, cx);
                true
            }
            _ => false,
        }
    }

    /// Handle Fuzzy Finder / Quick Open navigation (`j`/`k`/`↑`/`↓`/page).
    ///
    /// Returns `true` if the key was consumed (selection moved and scrolled
    /// into view). All other keys (query chars, backspace, enter) return
    /// `false` so the engine handles them via [`crate::meow_engine::EditorSession::handle_key`].
    ///
    /// The picker renders at most 14 rows, so the selection is clamped to
    /// `0..=13` to match the engine's existing clamp in
    /// [`crate::meow_engine::EditorSession::handle_file_picker_key`].
    pub(crate) fn handle_file_picker_nav(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        let sel = &mut self.session.vim.file_picker_selected;
        let consumed = match key {
            "j" | "down" => {
                *sel = (*sel + 1).min(13);
                true
            }
            "k" | "up" => {
                *sel = sel.saturating_sub(1);
                true
            }
            "G" => {
                *sel = 13;
                true
            }
            "ctrl+d" | "page-down" => {
                *sel = (*sel + 7).min(13);
                true
            }
            "ctrl+u" | "page-up" => {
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
