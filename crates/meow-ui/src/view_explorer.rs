use crate::view::EditorView;
use gpui::{Context, Keystroke};
use meow_core::Mode;

impl EditorView {
    /// Handle a key press while the file explorer sidebar is focused.
    ///
    /// `j`/`k`/`↑`/`↓` navigate, `Enter`/`l`/`→` open file or toggle folder,
    /// `h`/`←` collapse folder or jump to parent, `a` new file, `A` new
    /// folder, `r` rename, `d` delete (with `y/N` confirmation), `y` copy
    /// relative path, `Esc`/`q` return focus to editor while keeping sidebar
    /// open.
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
            "A" => {
                // New folder: start a create prompt pre-suffixed with `/` so
                // `prompt_confirm` creates a directory.
                if let Some(e) = &mut self.session.explorer {
                    e.start_prompt(meow_engine::explorer::ExplorerAction::Create);
                    if let Some(p) = e.prompt.as_mut() {
                        p.buf.push('/');
                    }
                    cx.notify();
                }
            }
            "r" => {
                self.explorer_rename(cx);
            }
            "d" => {
                self.explorer_delete(cx);
            }
            "y" => {
                self.explorer_copy_path(cx);
            }
            "R" => {
                // Refresh the explorer tree.
                if let Some(e) = &mut self.session.explorer {
                    e.refresh();
                }
                self.session.workspace.build_file_tree();
                cx.notify();
            }
            "escape" | "q" => {
                self.session.vim.mode = Mode::Normal;
                cx.notify();
            }
            key_char if key_char.len() == 1 => {
                // Fall through to the session/engine handler for keys like `R`
                // (refresh) that are handled at the engine level.
                let _ = key_char;
            }
            _ => {}
        }
    }

    /// Rename the selected explorer item inline.
    fn explorer_rename(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer
            && e.selected_item().is_some()
        {
            e.start_prompt(meow_engine::explorer::ExplorerAction::Rename);
            cx.notify();
        }
    }

    /// Delete the selected explorer item with inline `y/N` confirmation.
    fn explorer_delete(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.session.explorer
            && e.selected_item().is_some()
        {
            e.start_prompt(meow_engine::explorer::ExplorerAction::Delete);
            cx.notify();
        }
    }

    /// Copy the selected item's workspace-relative path to the clipboard.
    fn explorer_copy_path(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &self.session.explorer else {
            return;
        };
        let Some(item) = e.selected_item() else {
            return;
        };
        let rel = item
            .path
            .strip_prefix(
                self.session
                    .workspace
                    .root_dir
                    .as_deref()
                    .unwrap_or(std::path::Path::new("")),
            )
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| item.path.to_string_lossy().to_string());
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(rel.clone()));
        self.session
            .workspace
            .set_status(format!("Copied: {}", rel));
        cx.notify();
    }
}
