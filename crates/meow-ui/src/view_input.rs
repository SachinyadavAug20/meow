use crate::{luna, view::EditorView, view_bottom_panel, view_editing};
use gpui::{ClipboardItem, Context, KeyDownEvent, Window};
use meow_core::{
    KeyInput, Mode,
    buffer_kind::{BufferKind, PreviewMode},
};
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
        // Luna input takeover while the dock is open.
        if self.luna_open {
            luna::composer::handle_luna_input(self, event, cx);
            return;
        }
        // --- Step 2: Global chords that work EVERYWHERE ---
        // Image/SVG zoom when viewing an image preview (`+`/`-`/`=` zoom,
        // `0` reset to Fit).
        if self.handle_image_zoom_key(keystroke, cx) {
            return;
        }
        // Font zoom (Ctrl++/-/0).
        if ctrl && self.handle_font_zoom(keystroke, cx) {
            return;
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
            return;
        }
        // Ctrl+Shift+V -> toggle preview mode for Markdown / SVG buffer.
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
        // Ctrl+l -> toggle the Luna AI dock.
        if keystroke.key == "l" && ctrl {
            luna::toggle_luna(self);
            cx.notify();
            return;
        }
        // Ctrl+Tab / Ctrl+Shift+Tab -> next/prev tab.
        if keystroke.key == "tab" && ctrl {
            if keystroke.modifiers.shift {
                self.session.workspace.prev_buffer();
            } else {
                self.session.workspace.next_buffer();
            }
            view_editing::sync_cursor_view(self, window);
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
                view_editing::sync_cursor_view(self, window);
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
        // Editing keys (Ctrl+Z/C/X/A/D, Alt+Up/Down, Shift+Alt+Down).
        if self.handle_editing_keys(keystroke, cx) {
            return;
        }
        // --- Step 3: Active Modal / Overlay (captures ALL typing) ---
        if self.handle_theme_picker_key(event, window, cx) {
            return;
        }
        // Command Palette modal input (takes priority when open).
        if crate::view_palette::handle_palette_key(self, event, cx) {
            window.focus(&self.focus_handle);
            return;
        }
        // --- Step 4b: Fuzzy Finder / Quick Open navigation -------------------
        // `j`/`k`/`↑`/`↓` move the picker selection and scroll it into view so
        // the cursor never lands in the void; all other keys (query chars,
        // backspace, enter) fall through to the engine.
        if self.session.vim.mode == Mode::FilePicker && self.handle_file_picker_nav(keystroke, cx) {
            return;
        }
        // --- Step 4c: Active File Explorer ---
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
            view_editing::sync_cursor_view(self, window);
            cx.notify();
        }
        // --- Custom keymaps (.meow/keymaps.toml) ---
        if self.handle_custom_keymaps(keystroke, cx) {
            return;
        }
        // --- Preview scroll keys ---
        // When a non-editable preview (image / PDF / binary) or a Markdown
        // preview/split viewport is active, route scroll keys to the preview
        // viewport instead of the vim engine (which would otherwise move the
        // cursor in a read-only buffer).
        let is_preview = matches!(
            self.session.workspace.active_buffer().map(|b| b.kind),
            Some(BufferKind::Image) | Some(BufferKind::Pdf) | Some(BufferKind::Binary)
        ) || matches!(
            self.session
                .workspace
                .active_buffer()
                .map(|b| b.preview_mode),
            Some(PreviewMode::Preview) | Some(PreviewMode::Split)
        );
        if is_preview {
            match keystroke.key.as_str() {
                "g" | "home" => {
                    self.preview_scroll_handle.scroll_to_item(0);
                    return;
                }
                "G" | "end" => {
                    self.preview_scroll_handle.scroll_to_bottom();
                    return;
                }
                "j" | "down" => {
                    self.preview_scroll_handle
                        .scroll_to_item(self.preview_scroll_handle.top_item().saturating_add(1));
                    return;
                }
                "k" | "up" => {
                    self.preview_scroll_handle
                        .scroll_to_item(self.preview_scroll_handle.top_item().saturating_sub(1));
                    return;
                }
                "escape" | "q" => {
                    if self.session.workspace.sidebar_open {
                        self.session.vim.mode = Mode::FileExplorer;
                        if let Some(explorer) = &mut self.session.explorer
                            && let Some(buf) = self.session.workspace.active_buffer()
                            && let Some(path) = buf.path.as_deref()
                        {
                            explorer.reveal_path(path);
                        }
                    } else {
                        self.close_buffer(cx);
                    }
                    return;
                }
                _ => {}
            }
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
                self.open_config_file(meow_engine::config::global_config_path(), cx);
            }
            if outcome.config_open_local {
                self.init_workspace_config(cx);
            }
            // Refresh git status after a save so Explorer/tab badges stay current.
            if outcome.saved {
                self.refresh_git_status(cx);
            }
            view_editing::sync_cursor_view(self, window);
        }
        cx.notify();
    }
}
