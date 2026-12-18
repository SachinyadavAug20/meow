use crate::{luna, view::EditorView, view_editing};
use gpui::{ClipboardItem, Context, KeyDownEvent, Window};
use meow_core::{KeyInput, Mode};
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
        if self.handle_global_chords(keystroke, window, cx) {
            return;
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
        // --- Preview keys ---
        // When a non-editable preview (image / PDF / binary) or a Markdown /
        // Mermaid / SVG preview (PreviewMode::Preview) viewport is active,
        // route scroll and zoom keys to the preview viewport instead of the
        // vim engine (which would otherwise move the cursor in a read-only
        // buffer). This runs BEFORE `session.handle_key` so keystrokes never
        // leak into the hidden text buffer while in Preview mode.
        if self.is_preview_active() {
            // Image / SVG zoom keys (only for image and SVG previews).
            if self.is_image_or_svg_preview() {
                match keystroke.key.as_str() {
                    "=" | "plus" => {
                        self.zoom_preview_in(cx);
                        return;
                    }
                    "minus" => {
                        self.zoom_preview_out(cx);
                        return;
                    }
                    "0" => {
                        self.zoom_preview_reset(cx);
                        return;
                    }
                    "f" => {
                        self.toggle_preview_fit(cx);
                        return;
                    }
                    "c" => {
                        self.cycle_preview_bg(cx);
                        return;
                    }
                    _ => {}
                }
            }

            // Ctrl+D / Ctrl+U page-scroll the preview viewport.
            if keystroke.modifiers.control {
                match keystroke.key.as_str() {
                    "d" => {
                        let viewport_h = self.screen_rows as f32 * self.cell_h;
                        self.scroll_preview_by(viewport_h * 0.5, cx);
                        return;
                    }
                    "u" => {
                        let viewport_h = self.screen_rows as f32 * self.cell_h;
                        self.scroll_preview_by(-viewport_h * 0.5, cx);
                        return;
                    }
                    _ => {}
                }
            }
            match keystroke.key.as_str() {
                "PageDown" => {
                    let viewport_h = self.screen_rows as f32 * self.cell_h;
                    self.scroll_preview_by(viewport_h * 0.5, cx);
                    return;
                }
                "PageUp" => {
                    let viewport_h = self.screen_rows as f32 * self.cell_h;
                    self.scroll_preview_by(-viewport_h * 0.5, cx);
                    return;
                }
                "g" | "home" => {
                    self.scroll_preview_to_top(cx);
                    return;
                }
                "G" | "end" => {
                    self.scroll_preview_to_bottom(cx);
                    return;
                }
                "j" | "down" => {
                    self.scroll_preview_by(56.0, cx);
                    return;
                }
                "k" | "up" => {
                    self.scroll_preview_by(-56.0, cx);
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
