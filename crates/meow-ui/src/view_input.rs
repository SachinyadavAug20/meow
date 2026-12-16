use crate::{to_key_input, view::EditorView, view_bottom_panel};
use gpui::{ClipboardItem, Context, KeyDownEvent, Window};
use meow_core::{KeyInput, Mode};
use meow_engine::config::global_config_path;

/// Sync vertical/horizontal scroll to the active buffer's cursor position.
fn sync_cursor_view(view: &mut EditorView, window: &mut Window) {
    if let Some(buf) = view.session.workspace.active_buffer() {
        let pos = buf.cursor_position();
        view.sync_scroll(pos.line);
        let canvas_w = window.bounds().size.width.to_f64() as f32 - view.canvas_origin_x;
        view.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
    }
}
impl EditorView {
    /// Handle a key down on the editor canvas.
    ///
    /// Routes input to the appropriate mode-specific handler. Font zoom
    /// (Ctrl+=/-/0) and Live Grep input are handled here before any other
    /// processing.
    ///
    /// Dispatch order (highest priority first):
    ///  1. Focus establishment (always first, so keys are never lost)
    ///  2. Global chords (font zoom, Ctrl+p, Ctrl+f, Ctrl+Tab, Alt+1..9, Ctrl+w/q)
    ///  3. Active modal / overlay (Theme Picker, Command Palette — capture ALL keys)
    ///  4. Active File Explorer (j/k/Enter/h/l/a/Esc/q)
    ///  5. Home Screen (e/f/g/t/T/:/digits/<Space> leader) — BEFORE VimEngine!
    ///  6. Editor buffer (VimEngine Normal/Insert/Visual/Command/Search)
    pub(crate) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        let ctrl = keystroke.modifiers.control;
        // --- Step 1: Establish focus first so keys are NEVER lost ---
        if !self.focused {
            window.focus(&self.focus_handle);
            self.focused = true;
        }
        // --- Step 2: Global chords that work EVERYWHERE ---
        // Font zoom.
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
        // Ctrl+p -> Quick Open (fuzzy file finder). Typing `>` switches to the
        // Command Palette; typing `:N` jumps to line N. Ctrl+Shift+p opens the
        // Command Palette directly.
        if keystroke.key == "p" && ctrl {
            if keystroke.modifiers.shift {
                self.palette_open(cx);
            } else {
                self.session.workspace.home_screen = false;
                self.session.vim.mode = meow_core::Mode::FilePicker;
                self.session.vim.command_buf.clear();
                cx.notify();
            }
            return;
        }
        // Ctrl+Shift+V -> toggle preview mode (Code | Preview | Split) for the
        // active Markdown / SVG buffer.
        if keystroke.key == "v" && ctrl && keystroke.modifiers.shift {
            self.cycle_preview_mode(cx);
            return;
        }
        // Ctrl+g -> Go to Line (opens Quick Open pre-filled with `:`).
        if keystroke.key == "g" && ctrl {
            self.session.workspace.home_screen = false;
            self.session.vim.mode = meow_core::Mode::FilePicker;
            self.session.vim.command_buf = ":".to_string();
            cx.notify();
            return;
        }
        // Ctrl+f -> toggle Explorer sidebar (1-press toggle).
        if keystroke.key == "f" && ctrl {
            self.toggle_sidebar(cx);
            return;
        }
        // Ctrl+j -> toggle bottom console/tasks drawer.
        if keystroke.key == "j" && ctrl {
            view_bottom_panel::toggle_bottom_panel(self, cx);
            return;
        }
        // Ctrl+Tab / Ctrl+Shift+Tab -> next/prev tab.
        if keystroke.key == "tab" && ctrl {
            if keystroke.modifiers.shift {
                self.session.workspace.prev_buffer();
            } else {
                self.session.workspace.next_buffer();
            }
            sync_cursor_view(self, window);
            cx.notify();
            return;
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
                sync_cursor_view(self, window);
            }
            cx.notify();
            return;
        }
        // Ctrl+w / Ctrl+q -> close tab / quit cleanly.
        if ctrl {
            match keystroke.key.as_str() {
                "w" => {
                    self.close_buffer(cx);
                    return;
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
                        return;
                    }
                    cx.quit();
                    return;
                }
                "t" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+T -> reopen closed tab.
                    self.reopen_closed_tab(cx);
                    return;
                }
                "/" => {
                    // Ctrl+/ -> toggle line comment for the current line(s).
                    self.toggle_line_comment(cx);
                    return;
                }
                _ => {}
            }
        }
        // --- Step 3: Active Modal / Overlay (captures ALL typing) ---
        // Theme Picker modal input (takes priority when open).
        if self.theme_picker_open {
            let key = to_key_input(event).map(|k| k.to_core_key());
            if let Some(key) = key {
                match key {
                    KeyInput::Esc | KeyInput::Ctrl('[') => {
                        self.theme_picker_cancel(cx);
                        window.focus(&self.focus_handle);
                        return;
                    }
                    KeyInput::Enter => {
                        self.theme_picker_commit(cx);
                        window.focus(&self.focus_handle);
                        return;
                    }
                    KeyInput::Char('j') | KeyInput::Down => {
                        self.theme_picker_move(1, cx);
                        return;
                    }
                    KeyInput::Char('k') | KeyInput::Up => {
                        self.theme_picker_move(-1, cx);
                        return;
                    }
                    KeyInput::Char(c)
                        if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' =>
                    {
                        self.theme_picker_filter.push(c);
                        let filter = self.theme_picker_filter.clone();
                        self.theme_picker_set_filter(filter, cx);
                        return;
                    }
                    KeyInput::Backspace => {
                        self.theme_picker_filter.pop();
                        let filter = self.theme_picker_filter.clone();
                        self.theme_picker_set_filter(filter, cx);
                        return;
                    }
                    _ => {}
                }
            }
            return;
        }
        // Command Palette modal input (takes priority when open).
        if crate::view_palette::handle_palette_key(self, event, cx) {
            window.focus(&self.focus_handle);
            return;
        }
        // --- Step 4: Active File Explorer ---
        if self.session.vim.mode == Mode::FileExplorer {
            self.handle_explorer_key(keystroke, cx);
            return;
        }
        // --- Step 5: Home Screen — MUST intercept BEFORE VimEngine! ---
        if self.session.workspace.home_screen {
            self.handle_home_key(keystroke, window, cx);
            // Ensure focus is re-established on the root container so the
            // next key event is never lost.
            window.focus(&self.focus_handle);
            return;
        }
        // --- Step 6: Live Grep overlay (async debounced search) ---
        if self.session.vim.mode == Mode::LiveGrep {
            self.handle_live_grep_key(keystroke, window, cx);
            return;
        }
        // --- Quick Open prefix resolution (delegated to view_input_extra) ---
        if self.handle_quick_open_prefix(window, event, cx) {
            return;
        }
        // --- Clipboard sync: before a paste ---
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
            sync_cursor_view(self, window);
            cx.notify();
        }
        // --- Custom keymaps (.meow/keymaps.toml) ---
        if self.handle_custom_keymaps(keystroke, cx) {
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
            // --- Theme / config commands dispatched from `:theme` / `:config` ---
            if let Some(theme_id) = &outcome.theme_request {
                if theme_id.is_empty() {
                    self.theme_picker_open(cx);
                } else {
                    self.theme_engine.switch(theme_id);
                    self.theme = self.theme_engine.current_theme().clone();
                }
                cx.notify();
            }
            if outcome.config_reload {
                self.reload_config(cx);
            }
            if outcome.config_open_global {
                self.open_config_file(global_config_path(), cx);
            }
            if outcome.config_open_local {
                self.init_workspace_config(cx);
            }
            // Refresh git status after a save so Explorer/tab badges stay current.
            if outcome.saved {
                self.refresh_git_status(cx);
            }
            sync_cursor_view(self, window);
        }
        cx.notify();
    }
}
