//! `handle_ws_symbol_picker_key` — keyboard handling for the Workspace Symbol
//! sheet. Extracted from `overlays_ws_symbols.rs` to keep that file under the
//! LOC cap.

use crate::focus_stack::{ModalKind, UiLayer};
use crate::keymap_input::keystroke_printable_text;
use crate::view::EditorView;
use crate::view::view_nav_history::push_jump;
use gpui::{Context, Keystroke};
use meow_core::Position;
use meow_engine::workspace_symbols::filter_workspace_symbols;

impl EditorView {
    /// Handle keyboard input while the Workspace Symbol sheet is open.
    pub(crate) fn handle_ws_symbol_picker_key(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "escape" => {
                self.ws_symbol_picker.open = false;
                self.focus_stack
                    .remove(UiLayer::Modal(ModalKind::WsSymbols));
                cx.notify();
                true
            }
            "enter" => {
                let filtered = filter_workspace_symbols(
                    &self.ws_symbol_picker.items,
                    &self.ws_symbol_picker.query,
                    200,
                );
                if let Some(&sym) = filtered.get(self.ws_symbol_picker.selected) {
                    let line = sym.line;
                    let rel_path = sym.rel_path.clone();
                    let root = self.ws_symbol_root();
                    self.ws_symbol_picker.open = false;
                    self.focus_stack
                        .remove(UiLayer::Modal(ModalKind::WsSymbols));
                    cx.notify();
                    let path = root.join(&rel_path);
                    push_jump(self, &path, Position { line, col: 0 });
                    self.open_file_at(path, line, 0, cx);
                }
                true
            }
            "up" | "down" => {
                let n = filter_workspace_symbols(
                    &self.ws_symbol_picker.items,
                    &self.ws_symbol_picker.query,
                    200,
                )
                .len();
                if n == 0 {
                    return true;
                }
                let last = n.saturating_sub(1);
                match key {
                    "down" => {
                        self.ws_symbol_picker.selected =
                            (self.ws_symbol_picker.selected + 1).min(last)
                    }
                    "up" => {
                        self.ws_symbol_picker.selected =
                            self.ws_symbol_picker.selected.saturating_sub(1)
                    }
                    _ => {}
                }
                cx.notify();
                true
            }
            _ => {
                if key == "backspace" {
                    self.ws_symbol_picker.query.pop();
                    self.ws_symbol_picker.selected = 0;
                    cx.notify();
                    return true;
                }
                if let Some(t) = keystroke_printable_text(keystroke) {
                    let prev = self.ws_symbol_picker.query.len();
                    for ch in t.chars().filter(|c| !c.is_control()) {
                        self.ws_symbol_picker.query.push(ch);
                    }
                    if self.ws_symbol_picker.query.len() != prev {
                        self.ws_symbol_picker.selected = 0;
                        cx.notify();
                        return true;
                    }
                }
                false
            }
        }
    }
}
