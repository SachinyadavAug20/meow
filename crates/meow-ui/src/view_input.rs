use crate::view::EditorView;
use gpui::{ClipboardItem, Context, KeyDownEvent, Keystroke, Window};
use meow_core::{KeyInput, Mode};

impl EditorView {
    /// Handle a key down on the editor canvas.
    ///
    /// Routes input to the appropriate mode-specific handler. Font zoom
    /// (Ctrl+=/-/0) and Live Grep input are handled here before any other
    /// processing.
    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let ctrl = keystroke.modifiers.control;

        // --- Font zoom: works in every input context ---
        if ctrl {
            match keystroke.key.as_str() {
                "=" | "plus" => {
                    self.set_font_size(self.font_size + 1.0, cx);
                    return;
                }
                "minus" => {
                    self.set_font_size(self.font_size - 1.0, cx);
                    return;
                }
                "0" => {
                    self.set_font_size(14.0, cx);
                    return;
                }
                _ => {}
            }
        }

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

        // --- Live Grep: async debounced search — never block the UI thread on
        // keystrokes. Handle all input here and do not forward to the vim engine.
        if self.session.vim.mode == Mode::LiveGrep {
            self.handle_live_grep_key(keystroke, window, cx);
            return;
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

    /// Set the editor font size, clamped to [10.0, 26.0], re-deriving
    /// `cell_h` and invalidating the shaped-line cache so zoom is crisp.
    pub(crate) fn set_font_size(&mut self, new_size: f32, cx: &mut Context<Self>) {
        let clamped = new_size.clamp(10.0, 26.0);
        if (clamped - self.font_size).abs() < f32::EPSILON {
            return;
        }
        self.font_size = clamped;
        // Re-derive cell height from font size (line height ~1.55×).
        self.cell_h = (clamped * 1.55).round();
        // Invalidate shaped-line cache so all lines re-shape at the new size.
        self.shaped_line_cache = crate::canvas_cache::ShapedLineCache::new();
        cx.notify();
    }
}

/// Collect all file paths under a file tree entry (recursive).
pub(crate) fn collect_files(entry: &meow_engine::workspace::FileEntry) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if !entry.is_dir {
        out.push(entry.path.clone());
    }
    for child in &entry.children {
        out.extend(collect_files(child));
    }
    out
}
