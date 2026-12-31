use crate::view::EditorView;
use crate::view::view_scroll::{EXPLORER_SCROLLOFF, explorer_scroll_target};
use gpui::{Context, Keystroke, ScrollStrategy};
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
        let shift = keystroke.modifiers.shift;
        let ctrl = keystroke.modifiers.control;

        // --- `gg` / `G` navigation -------------------------------------------
        // Shift+G jumps to the bottom BEFORE the pending-`g` check, so a
        // shifted `g` (arriving as key=="g" + modifiers.shift on Wayland)
        // never starts a `gg` sequence.
        if key == "g"
            && shift
            && self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| !e.items.is_empty())
        {
            if let Some(e) = &mut self.session.explorer {
                e.selected = e.items.len() - 1;
                let selected = e.selected;
                self.scroll_explorer_to(selected, ScrollStrategy::Center);
            }
            cx.notify();
            return;
        }
        // A lone `g` opens a pending-`g` state; a second `g` jumps to the top.
        // Any other key while pending is processed normally (the `g` is dropped
        // so `gj`/`gk` behave like `j`/`k`).
        if key == "g"
            && !shift
            && self
                .session
                .explorer
                .as_ref()
                .is_some_and(|e| !e.items.is_empty())
        {
            if self.explorer_g_pending {
                self.explorer_g_pending = false;
                if let Some(e) = &mut self.session.explorer {
                    e.selected = 0;
                    let selected = e.selected;
                    self.scroll_explorer_to(selected, ScrollStrategy::Center);
                }
                cx.notify();
                return;
            }
            self.explorer_g_pending = true;
            cx.notify();
            return;
        }
        if self.explorer_g_pending {
            self.explorer_g_pending = false;
        }

        match key {
            "j" | "down" => {
                if let Some(e) = &mut self.session.explorer {
                    e.selected = (e.selected + 1).min(e.items.len().saturating_sub(1));
                    let total = e.items.len();
                    let selected = e.selected;
                    let target = explorer_scroll_target(selected, true, total, EXPLORER_SCROLLOFF);
                    self.scroll_explorer_to(target, ScrollStrategy::Bottom);
                }
                cx.notify();
            }
            "k" | "up" => {
                if let Some(e) = &mut self.session.explorer {
                    e.selected = e.selected.saturating_sub(1);
                    let total = e.items.len();
                    let selected = e.selected;
                    let target = explorer_scroll_target(selected, false, total, EXPLORER_SCROLLOFF);
                    self.scroll_explorer_to(target, ScrollStrategy::Top);
                }
                cx.notify();
            }
            "G" => {
                if let Some(e) = &mut self.session.explorer
                    && !e.items.is_empty()
                {
                    e.selected = e.items.len() - 1;
                    let selected = e.selected;
                    self.scroll_explorer_to(selected, ScrollStrategy::Center);
                    cx.notify();
                }
            }
            // GPUI sends `d`/`u` with `modifiers.control` (never the literal
            // strings "ctrl+d"/"ctrl+u") and "pagedown"/"pageup".
            "d" if ctrl => {
                if let Some(e) = &mut self.session.explorer
                    && !e.items.is_empty()
                {
                    let page = 12usize;
                    e.selected = (e.selected + page).min(e.items.len().saturating_sub(1));
                    let total = e.items.len();
                    let selected = e.selected;
                    let target = explorer_scroll_target(selected, true, total, EXPLORER_SCROLLOFF);
                    self.scroll_explorer_to(target, ScrollStrategy::Bottom);
                    cx.notify();
                }
            }
            "u" if ctrl => {
                if let Some(e) = &mut self.session.explorer {
                    e.selected = e.selected.saturating_sub(12);
                    let total = e.items.len();
                    let selected = e.selected;
                    let target = explorer_scroll_target(selected, false, total, EXPLORER_SCROLLOFF);
                    self.scroll_explorer_to(target, ScrollStrategy::Top);
                    cx.notify();
                }
            }
            "pagedown" => {
                if let Some(e) = &mut self.session.explorer
                    && !e.items.is_empty()
                {
                    let page = 12usize;
                    e.selected = (e.selected + page).min(e.items.len().saturating_sub(1));
                    let total = e.items.len();
                    let selected = e.selected;
                    let target = explorer_scroll_target(selected, true, total, EXPLORER_SCROLLOFF);
                    self.scroll_explorer_to(target, ScrollStrategy::Bottom);
                    cx.notify();
                }
            }
            "pageup" => {
                if let Some(e) = &mut self.session.explorer {
                    e.selected = e.selected.saturating_sub(12);
                    let total = e.items.len();
                    let selected = e.selected;
                    let target = explorer_scroll_target(selected, false, total, EXPLORER_SCROLLOFF);
                    self.scroll_explorer_to(target, ScrollStrategy::Top);
                    cx.notify();
                }
            }
            "enter" | "l" | "right" => {
                let path = self
                    .session
                    .explorer
                    .as_ref()
                    .and_then(|e| e.items.get(e.selected))
                    .filter(|item| !item.is_dir)
                    .map(|item| item.path.clone());
                if let Some(path) = path {
                    self.open_file(path, cx);
                    self.session.vim.mode = Mode::Normal;
                } else if let Some(e) = &mut self.session.explorer
                    && !e.items.is_empty()
                {
                    e.toggle_dir();
                    let selected = e.selected;
                    self.scroll_explorer_to(selected, ScrollStrategy::Top);
                }
                cx.notify();
            }
            "h" | "left" => {
                if let Some(e) = &mut self.session.explorer
                    && e.items.get(e.selected).is_some_and(|item| item.is_dir)
                {
                    e.toggle_dir();
                    let selected = e.selected;
                    self.scroll_explorer_to(selected, ScrollStrategy::Top);
                } else {
                    self.session.vim.mode = Mode::Normal;
                }
                cx.notify();
            }
            "a" if keystroke.modifiers.shift => {
                // Shift+A -> New Folder (Wayland may yield "a" + shift).
                if let Some(e) = &mut self.session.explorer {
                    e.start_prompt(meow_engine::explorer::ExplorerAction::Create);
                    cx.notify();
                }
            }
            "A" => {
                // New folder: create a directory inside the selected parent
                // folder (never at filesystem root /).
                if let Some(e) = &mut self.session.explorer {
                    e.start_prompt(meow_engine::explorer::ExplorerAction::Create);
                    cx.notify();
                }
            }
            "r" if keystroke.modifiers.shift => {
                // Shift+R -> Refresh (Wayland may yield "r" + shift).
                if let Some(e) = &mut self.session.explorer {
                    e.refresh();
                    let selected = e.selected;
                    self.scroll_explorer_to(selected, ScrollStrategy::Top);
                }
                self.session.workspace.build_file_tree();
                cx.notify();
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
            "escape" | "q" => {
                // Close the Explorer sidebar and return focus to the active
                // editor tab (or Home Screen if no tabs are open).
                self.session.workspace.sidebar_open = false;
                if self.session.workspace.buffers.is_empty() {
                    self.session.workspace.home_screen = true;
                    self.session.vim.mode = Mode::Normal;
                } else {
                    self.session.vim.mode = Mode::Normal;
                }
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
        self.push_toast(
            crate::toast::ToastKind::Info,
            format!("Copied path: {rel}"),
            cx,
        );
        cx.notify();
    }

    /// Delegates to [`crate::view::view_scroll::scroll_explorer_to`] with a
    /// `ScrollStrategy` instead of a `bool`.
    pub(crate) fn scroll_explorer_to(&mut self, idx: usize, strategy: ScrollStrategy) {
        crate::view::view_scroll::scroll_explorer_to(self, idx, strategy);
    }
}
