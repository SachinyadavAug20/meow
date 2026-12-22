//! Extra EditorView input handling — Quick Open prefix resolution and
//! git-status refresh. Kept separate so `view_input.rs` stays under 300 LOC.

use crate::{luna, view::EditorView, view_editing};
use gpui::{Context, KeyDownEvent, Window};
use meow_core::{KeyInput, Mode};
use meow_engine::session_quit::QuitOutcome;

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
                "/" => {
                    // Ctrl+/ -> toggle line comment for the current line(s).
                    self.toggle_line_comment(cx);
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

    /// Handle keyboard input while the Find & Replace overlay is open.
    ///
    /// Printable characters append to the Find query (re-finding on every
    /// keystroke). Backspace removes the last character. Enter jumps to the
    /// next match. Esc closes the overlay.
    pub(crate) fn handle_find_replace_key(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();

        // Esc -> close overlay.
        if key == "escape" {
            self.find_replace_open = false;
            self.find_replace.active_index = None;
            cx.notify();
            return true;
        }

        // Enter -> next match.
        if key == "enter" {
            self.find_replace.next_match();
            cx.notify();
            return true;
        }

        // Printable characters -> append to Find query and re-find.
        if let Some(ch) = keystroke.key_char.as_deref()
            && !ch.is_empty()
            && !keystroke.modifiers.control
            && !keystroke.modifiers.alt
        {
            let c = ch.chars().next().unwrap_or('\0');
            if c != '\0' && c != '\n' && c != '\r' {
                self.find_replace.query.push(c);
                if let Some(buf) = self.session.workspace.active_buffer() {
                    self.find_replace.find_all(buf);
                }
                cx.notify();
                return true;
            }
        }

        // Backspace -> remove last char from query and re-find.
        if key == "backspace" {
            self.find_replace.query.pop();
            if let Some(buf) = self.session.workspace.active_buffer() {
                self.find_replace.find_all(buf);
            }
            cx.notify();
            return true;
        }

        false
    }
}
