use crate::view::EditorView;
use gpui::{Context, Keystroke};
use meow_core::Mode;

impl EditorView {
    /// Handle a key press while the file explorer sidebar is focused.
    ///
    /// `j`/`k`/`↑`/`↓` navigate, `Enter`/`l`/`→` open file or toggle folder,
    /// `h`/`←` collapse folder or jump to parent, `a` new file, `Esc`/`q`
    /// return focus to editor/home while keeping sidebar open.
    pub(crate) fn handle_explorer_key(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        let key = keystroke.key.as_str();
        match key {
            "j" | "down" => {
                if let Some(e) = &mut self.session.explorer {
                    let next = (e.selected + 1).min(e.items.len().saturating_sub(1));
                    e.selected = next;
                    cx.notify();
                }
            }
            "k" | "up" => {
                if let Some(e) = &mut self.session.explorer {
                    e.selected = e.selected.saturating_sub(1);
                    cx.notify();
                }
            }
            "enter" | "l" | "right" => {
                let path = if let Some(e) = &self.session.explorer {
                    if e.items.is_empty() {
                        None
                    } else {
                        let item = &e.items[e.selected];
                        if item.is_dir {
                            None
                        } else {
                            Some(item.path.clone())
                        }
                    }
                } else {
                    None
                };
                if let Some(path) = path {
                    self.open_file(path, cx);
                    self.session.vim.mode = Mode::Normal;
                } else if let Some(e) = &mut self.session.explorer
                    && !e.items.is_empty()
                {
                    e.toggle_dir();
                }
                cx.notify();
            }
            "h" | "left" => {
                if let Some(e) = &mut self.session.explorer {
                    if e.items[e.selected].is_dir {
                        e.toggle_dir();
                    } else {
                        self.session.vim.mode = Mode::Normal;
                    }
                }
                cx.notify();
            }
            "a" => {
                self.explorer_new_file(cx);
            }
            "escape" | "q" => {
                self.session.vim.mode = Mode::Normal;
                cx.notify();
            }
            _ => {}
        }
    }
}
