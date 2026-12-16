use gpui::{Context, Keystroke, Window};
use meow_core::Mode;
use meow_engine::NVIM_TUTOR_TEXT;
use std::path::PathBuf;

use crate::view::EditorView;

impl EditorView {
    /// Handle a key down on the Home Screen. These shortcuts work regardless of
    /// vim mode because the Home Screen is its own input context.
    ///
    /// On Linux/Wayland, shifted characters (e.g. `T`, `:`) can arrive either
    /// as `keystroke.key == "t"` + `modifiers.shift == true` or as
    /// `keystroke.key_char == Some("T")`. We check both so every Home Screen
    /// key fires reliably.
    pub(crate) fn handle_home_key(
        &mut self,
        keystroke: &Keystroke,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = keystroke.key.as_str();
        let key_char = keystroke.key_char.as_deref().unwrap_or(key);
        let ctrl = keystroke.modifiers.control;

        // Normalize: prefer the actual typed character (key_char) so Shift+t
        // reads as "T" and Shift+; reads as ":" on Wayland/Linux.
        let ch = key_char;

        // --- `<Space>` leader sequences (work from Home too) ---
        if self.session.workspace.space_leader_pending {
            self.session.workspace.space_leader_pending = false;
            match ch {
                "f" => {
                    self.session.workspace.home_screen = false;
                    self.session.vim.mode = Mode::FilePicker;
                    cx.notify();
                    return;
                }
                "g" => {
                    self.session.workspace.home_screen = false;
                    self.session.vim.mode = Mode::LiveGrep;
                    cx.notify();
                    return;
                }
                "t" | "T" => {
                    self.session.workspace.home_screen = false;
                    self.session.workspace.toggle_sidebar();
                    cx.notify();
                    return;
                }
                "p" => {
                    self.palette_open(cx);
                    return;
                }
                "e" => {
                    self.focused = false;
                    self.session.workspace.home_screen = false;
                    self.new_scratch(cx);
                    self.session.vim.mode = Mode::Normal;
                    cx.notify();
                    return;
                }
                _ => {}
            }
            // Unknown leader sequence — fall through to normal handling.
        }

        // Single `<Space>` by itself opens the leader; the next key completes it.
        if ch == " " && !ctrl {
            self.session.workspace.space_leader_pending = true;
            cx.notify();
            return;
        }

        match ch {
            "e" | "n" => {
                // New buffer, leave Home Screen, focus Editor in Normal mode.
                self.focused = false;
                self.session.workspace.home_screen = false;
                self.new_scratch(cx);
                self.session.vim.mode = Mode::Normal;
                cx.notify();
            }
            "f" => {
                if ctrl {
                    // Ctrl+f = toggle Explorer sidebar (3-state behavior).
                    self.session.workspace.home_screen = false;
                    self.toggle_sidebar(cx);
                } else {
                    // Open fuzzy file picker.
                    self.session.workspace.home_screen = false;
                    self.open_file_picker(cx);
                }
            }
            "p" if ctrl => {
                // Ctrl+p = open Quick Open (fuzzy file picker).
                // Ctrl+Shift+p = open Command Palette.
                if keystroke.modifiers.shift {
                    self.palette_open(cx);
                } else {
                    self.session.workspace.home_screen = false;
                    self.open_file_picker(cx);
                }
            }
            "g" => {
                // g (or Ctrl+g) = open live grep.
                self.session.workspace.home_screen = false;
                self.open_live_grep(cx);
            }
            "t" => {
                // t = toggle & focus File Explorer sidebar.
                self.session.workspace.home_screen = false;
                self.toggle_sidebar(cx);
            }
            "T" => {
                // Built-in interactive tutor buffer.
                self.session.workspace.home_screen = false;
                self.focused = false;
                self.open_tutor_buffer(cx);
                cx.notify();
            }
            ":" => {
                // Open command bar.
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::Command;
                cx.notify();
            }
            "q" => {
                cx.quit();
            }
            key if key.len() == 1 && key.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                // Open MRU/project file by index.
                if let Some(idx) = key.chars().next().and_then(|c| c.to_digit(10)) {
                    self.open_mru_file(idx as usize, cx);
                }
            }
            _ => {}
        }
    }

    /// Open a tutor buffer with the full Interactive Tutor text.
    ///
    /// If a `Tutor` tab is already open, switches to it instead of creating a
    /// duplicate. The buffer is titled `"Tutor"` (not `"scratch"`).
    pub(crate) fn open_tutor_buffer(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.focused = false;

        // Reuse an existing `Tutor` tab rather than duplicating it.
        if let Some(idx) = self
            .session
            .workspace
            .buffers
            .iter()
            .position(|b| b.title() == "Tutor")
        {
            self.session.workspace.active_buffer = idx;
            self.session.vim.mode = Mode::Normal;
            cx.notify();
            return;
        }

        let mut buf = meow_core::Buffer::empty();
        buf.display_title = Some("Tutor".to_string());
        buf.insert_str(meow_core::Position::origin(), NVIM_TUTOR_TEXT);
        // insert_str leaves the cursor at end of text; reset to line 1, col 1
        // so the tutor opens at the very top instead of the last line.
        buf.set_cursor_position(meow_core::Position { line: 0, col: 0 });
        buf.dirty = false;
        self.session.workspace.buffers.push(buf);
        self.session.workspace.active_buffer = self.session.workspace.buffers.len() - 1;
        // Reset vertical scroll so the tutor starts at line 1.
        self.session.workspace.scroll_top = 0;
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    /// Open an MRU/project file by index (0-based into the combined file list).
    ///
    /// Ordering matches the Home Screen card: MRU recent files from
    /// `state_store` first, then workspace files. Delegates to `open_file`.
    pub(crate) fn open_mru_file(&mut self, idx: usize, cx: &mut Context<Self>) {
        // MRU recent files (newest first) from session state.
        let mut files: Vec<PathBuf> = self.state_store.recent_files().to_vec();
        // Then workspace files not already in the MRU list.
        let workspace_files: Vec<_> = self
            .session
            .workspace
            .file_tree
            .iter()
            .flat_map(crate::home_files::collect_files)
            .collect();
        for f in workspace_files {
            if !files.contains(&f) {
                files.push(f);
            }
        }
        if let Some(path) = files.get(idx).cloned() {
            self.session.workspace.home_screen = false;
            self.open_file(path, cx);
        }
    }
}
