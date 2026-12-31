//! Editing operations: copy/cut, word selection, and global editing key chord
//! handling. Line move/duplicate/sort live in `crate::view::view_line_ops`.
use crate::view::EditorView;
use gpui::{ClipboardItem, Context, Keystroke, Window};
use meow_core::{KeyInput, Mode, Selection};
/// Sync vertical/horizontal scroll to the active buffer's cursor position.
pub(crate) fn sync_cursor_view(view: &mut EditorView, window: &mut Window) {
    if let Some(buf) = view.session.workspace.active_buffer() {
        let pos = buf.cursor_position();
        view.sync_scroll(pos.line);
        let canvas_w =
            window.bounds().size.width.to_f64() as f32 - view.canvas_hitbox.get().origin_x;
        view.sync_horizontal_scroll(pos.line, pos.col, canvas_w);
    }
}

impl EditorView {
    /// Handle editing-related key chords (Ctrl+Z/C/X/A/D, Alt+Up/Down,
    /// Shift+Alt+Down) before Vim engine dispatch. Returns `true` if the key
    /// was consumed.
    pub(crate) fn handle_editing_keys(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let ctrl = keystroke.modifiers.control;

        if ctrl {
            match keystroke.key.as_str() {
                "Z" if keystroke.modifiers.shift => {
                    // Ctrl+Shift+Z -> redo. Match before plain "z" so that on
                    // Wayland (where Ctrl+Shift+Z may yield "z" + shift rather
                    // than "Z") redo still works.
                    self.session.handle_key(KeyInput::Ctrl('r'));
                    return true;
                }
                "z" => {
                    // Ctrl+Z -> undo.
                    self.session.handle_key(KeyInput::Ctrl('z'));
                    return true;
                }
                "c" => {
                    // Ctrl+C -> copy selection (Normal/Visual).
                    if matches!(
                        self.session.vim.mode,
                        Mode::Normal | Mode::Visual | Mode::VisualLine
                    ) {
                        self.copy_selection(cx);
                    }
                    return true;
                }
                "x" => {
                    // Ctrl+X -> cut selection (Normal/Visual).
                    if matches!(
                        self.session.vim.mode,
                        Mode::Normal | Mode::Visual | Mode::VisualLine
                    ) {
                        self.cut_selection(cx);
                    }
                    return true;
                }
                "a" => {
                    // Ctrl+A -> select all (Normal mode).
                    if matches!(self.session.vim.mode, Mode::Normal) {
                        self.select_all(cx);
                    }
                    return true;
                }
                "o" => {
                    // Ctrl+O -> jump back through the LSP jumplist (Normal mode).
                    if matches!(self.session.vim.mode, Mode::Normal)
                        && let Some(entry) = self.session.lsp_state.jumplist.jump_back()
                    {
                        self.open_file_at(entry.path, entry.line, entry.col, cx);
                    }
                    return true;
                }
                "i" => {
                    // Ctrl+I -> jump forward through the LSP jumplist (Normal mode).
                    if matches!(self.session.vim.mode, Mode::Normal)
                        && let Some(entry) = self.session.lsp_state.jumplist.jump_forward()
                    {
                        self.open_file_at(entry.path, entry.line, entry.col, cx);
                    }
                    return true;
                }
                "d" => {
                    // Ctrl+D: Normal mode keeps Neovim half-page-down parity
                    // (let the vim engine scroll). Insert/Visual mode
                    // quick-selects the word under the cursor into Find &
                    // Replace.
                    if matches!(self.session.vim.mode, Mode::Normal) {
                        return false;
                    }
                    self.quick_select_next_occurrence(cx);
                    return true;
                }
                _ => {}
            }
        }

        // Alt+Up / Alt+Down -> move line up/down (delegated to view_line_ops).
        // Alt+O -> toggle the Outline sidebar panel.
        if keystroke.modifiers.alt && !ctrl {
            match keystroke.key.as_str() {
                "o" => {
                    self.toggle_outline(cx);
                    return true;
                }
                "up" => {
                    self.move_selection_up(cx);
                    return true;
                }
                "down" => {
                    if keystroke.modifiers.shift {
                        self.duplicate_selection_down(cx);
                    } else {
                        self.move_selection_down(cx);
                    }
                    return true;
                }
                _ => {}
            }
        }

        false
    }

    /// Copy the current selection to the OS clipboard (Ctrl+C).
    pub(crate) fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let text = self.selected_text();
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        cx.notify();
    }

    /// Cut the current selection to the OS clipboard (Ctrl+X).
    pub(crate) fn cut_selection(&mut self, cx: &mut Context<Self>) {
        let text = self.selected_text();
        if text.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        let anchor = self.session.selection.anchor;
        let head = self.session.selection.head;
        let (start, end) = if anchor < head {
            (anchor, head)
        } else {
            (head, anchor)
        };
        let Some(buf) = self.session.workspace.active_buffer_mut() else {
            return;
        };
        let start_char = buf.pos_to_char(start);
        let end_char = buf.pos_to_char_inclusive(end);
        buf.delete_range(start_char, end_char);
        buf.set_cursor_position(start);
        self.session.selection = Selection::caret(start);
        self.session.vim.mode = Mode::Normal;
        cx.notify();
    }

    /// Return the text of the current selection, or empty string if none.
    fn selected_text(&self) -> String {
        let Some(buf) = self.session.workspace.active_buffer() else {
            return String::new();
        };
        let anchor = self.session.selection.anchor;
        let head = self.session.selection.head;
        if anchor == head {
            return String::new();
        }
        let (start, end) = if anchor < head {
            (anchor, head)
        } else {
            (head, anchor)
        };
        buf.text_between(start, end)
    }
}
