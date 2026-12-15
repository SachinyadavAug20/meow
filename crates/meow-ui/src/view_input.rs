use crate::tutor;
use crate::view::EditorView;
use crate::view::collect_files;
use gpui::{ClipboardItem, Context, KeyDownEvent, Keystroke, MouseButton, Window};
use meow_core::{KeyInput, Mode};

impl EditorView {
    /// Handle a key down on the Home Screen. These shortcuts work regardless of
    /// vim mode because the Home Screen is its own input context.
    fn handle_home_key(
        &mut self,
        keystroke: &Keystroke,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = keystroke.key.as_str();
        let ctrl = keystroke.modifiers.control;

        match key {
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
                    // Ctrl+f = open explorer sidebar.
                    self.session.workspace.home_screen = false;
                    self.session.workspace.toggle_sidebar();
                    cx.notify();
                } else {
                    // Open fuzzy file picker.
                    self.session.workspace.home_screen = false;
                    self.session.vim.mode = Mode::FilePicker;
                    cx.notify();
                }
            }
            "p" if ctrl => {
                // Ctrl+p = open fuzzy file picker.
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::FilePicker;
                cx.notify();
            }
            "g" if ctrl => {
                // Ctrl+g = open live grep.
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::LiveGrep;
                cx.notify();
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

    /// Open a tutor buffer with Lessons 1–7 text in the Editor immediately.
    pub(crate) fn open_tutor_buffer(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.focused = false;
        let mut buf = meow_core::Buffer::empty();
        buf.insert_str(meow_core::Position::origin(), &tutor::tutor_text());
        buf.dirty = false;
        self.session.workspace.buffers.push(buf);
        self.session.workspace.active_buffer = self.session.workspace.buffers.len() - 1;
        // Reset vertical scroll so the tutor starts at line 1.
        self.session.workspace.scroll_top = 0;
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    /// Open an MRU/project file by index (0-based into workspace file list).
    pub(crate) fn open_mru_file(&mut self, idx: usize, cx: &mut Context<Self>) {
        // Collect project files from the file tree.
        let mut files: Vec<_> = self
            .session
            .workspace
            .file_tree
            .iter()
            .flat_map(collect_files)
            .collect();
        files.sort();
        files.dedup();
        if let Some(path) = files.get(idx).cloned() {
            self.session.workspace.open_file(&path);
            cx.notify();
        }
    }

    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;

        // --- Home Screen input context: intercept before vim engine ---
        if self.session.workspace.home_screen {
            self.handle_home_key(keystroke, window, cx);
            return;
        }

        // Ensure focus is established on the editor area.
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }

        // --- Clipboard sync: before a paste (`p`/`P` in Normal/Visual, or
        // `Ctrl+v` in Insert), check the OS clipboard. If it differs from the
        // last text meow wrote, use it as the external paste text.
        if self.should_read_clipboard_on_paste(keystroke)
            && let Some(item) = cx.read_from_clipboard()
            && let Some(text) = item.text()
            && self.last_clipboard_write.as_ref() != Some(&text)
        {
            self.session.vim.external_paste_text = Some(text);
        }
        // Ctrl+v in Insert mode: paste from OS clipboard as literal text.
        if matches!(self.session.vim.mode, Mode::Insert)
            && keystroke.key == "v"
            && keystroke.modifiers.control
            && let Some(item) = cx.read_from_clipboard()
            && let Some(text) = item.text()
        {
            for ch in text.chars() {
                let outcome = self.session.handle_key(KeyInput::Char(ch));
                if outcome.quit {
                    cx.quit();
                }
            }
            if let Some(buf) = self.session.workspace.active_buffer() {
                let pos = buf.cursor_position();
                self.sync_scroll(pos.line);
                let canvas_w = window.bounds().size.width.to_f64() as f32 - self.canvas_origin_x;
                self.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
            }
            cx.notify();
        }

        // --- Tab switching: Ctrl+Tab / Ctrl+Shift+Tab ---
        if keystroke.key == "tab" && keystroke.modifiers.control {
            if keystroke.modifiers.shift {
                self.session.workspace.prev_buffer();
            } else {
                self.session.workspace.next_buffer();
            }
            if let Some(buf) = self.session.workspace.active_buffer() {
                let pos = buf.cursor_position();
                self.sync_scroll(pos.line);
                let canvas_w = window.bounds().size.width.to_f64() as f32 - self.canvas_origin_x;
                self.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
            }
            cx.notify();
            return;
        }

        if let Some(key_input) = crate::keymap::to_key_input(event) {
            let outcome = self.session.handle_key(key_input.to_core_key());
            if outcome.quit {
                cx.quit();
            }
            // Write yanked/deleted text to the OS clipboard (unnamed register only).
            if let Some(text) = &outcome.clipboard_write
                && self.last_clipboard_write.as_ref() != Some(text)
            {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                self.last_clipboard_write = Some(text.clone());
            }
            if let Some(buf) = self.session.workspace.active_buffer() {
                let pos = buf.cursor_position();
                self.sync_scroll(pos.line);
                let canvas_w = window.bounds().size.width.to_f64() as f32 - self.canvas_origin_x;
                self.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
            }
        }
        cx.notify();
    }

    /// Returns true if the key is a paste (`p`/`P`) in Normal or Visual mode,
    /// which should check the OS clipboard for external content.
    fn should_read_clipboard_on_paste(&self, keystroke: &Keystroke) -> bool {
        let key = keystroke.key.as_str();
        matches!(key, "p" | "P")
            && matches!(
                self.session.vim.mode,
                Mode::Normal | Mode::Visual | Mode::VisualLine
            )
    }

    pub(crate) fn handle_scroll_wheel(
        &mut self,
        event: &gpui::ScrollWheelEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta = event.delta.pixel_delta(gpui::px(14.0));
        let shift = event.modifiers.shift;

        // Horizontal scroll (Shift + wheel, or x delta).
        let dx = delta.x.to_f64();
        if dx.abs() >= 1.0 || shift {
            let cols = if dx.abs() >= 1.0 {
                if dx > 0.0 { 3 } else { -3 }
            } else if shift && delta.y.to_f64().abs() >= 1.0 {
                if delta.y.to_f64() > 0.0 { 3 } else { -3 }
            } else {
                0
            };
            self.session.workspace.scroll_left = self
                .session
                .workspace
                .scroll_left
                .saturating_add_signed(cols);
            cx.notify();
            return;
        }

        // Vertical scroll.
        if delta.y.to_f64().abs() < 1.0 {
            return;
        }
        self.session.workspace.scroll_top = self
            .session
            .workspace
            .scroll_top
            .saturating_add_signed(if delta.y.to_f64() > 0.0 { 3 } else { -3 });
        cx.notify();
    }

    pub(crate) fn handle_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        let canvas_x = event.position.x.to_f64() as f32 - self.canvas_origin_x;
        if canvas_x < 0.0 {
            return;
        }
        let canvas_y = event.position.y.to_f64() as f32 - crate::tab_bar::TAB_BAR_HEIGHT;
        let line = (self.session.workspace.scroll_top as f32 + canvas_y / self.cell_h) as usize;
        let col = if canvas_x <= crate::canvas_painting::LINE_NUMBER_WIDTH {
            0
        } else {
            ((canvas_x - crate::canvas_painting::LINE_NUMBER_WIDTH) / self.cell_w) as usize
        };
        let Some(buf) = self.get_buffer() else {
            return;
        };
        let pos = buf.clamp_pos(meow_core::Position { line, col }, true);
        if let Some(b) = self.session.workspace.active_buffer_mut() {
            b.set_cursor_position(pos);
        }
        self.session.selection = meow_core::Selection::caret(pos);
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }
}
