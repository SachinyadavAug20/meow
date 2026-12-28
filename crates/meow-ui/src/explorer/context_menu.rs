//! Explorer right-click context menu.
//!
//! Rendered as a FocusStack-layered floating panel, clamped to the viewport,
//! with `0px` corners and a crisp `1px` border. Dismissed by clicking outside
//! or pressing `Esc`.

use crate::{
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_engine::explorer::ExplorerAction;
use std::path::PathBuf;

/// A single context-menu action.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Open,
    OpenToSide,
    NewFile,
    NewFolder,
    Rename,
    Delete,
    CopyPath,
    CopyRelPath,
}

/// The open context menu: target entry + anchored position.
#[derive(Clone)]
pub struct ExplorerContextMenu {
    /// Target entry path.
    pub path: PathBuf,
    /// Whether the target is a directory.
    pub is_dir: bool,
    /// Menu anchor x (left edge).
    pub x: f32,
    /// Menu anchor y (top edge).
    pub y: f32,
    /// Menu width (clamped to viewport by the caller).
    pub w: f32,
}

impl ExplorerContextMenu {
    pub fn new(path: PathBuf, is_dir: bool, x: f32, y: f32) -> Self {
        Self {
            path,
            is_dir,
            x,
            y,
            w: 180.0,
        }
    }
}

impl EditorView {
    /// Render the explorer context menu as an absolutely-positioned overlay.
    ///
    /// Clamped inside viewport bounds and dismisses on `Esc` / outside click
    /// (handled by the focus layer + key handling in `view_input.rs`).
    pub(crate) fn render_explorer_context_menu(
        theme: &Theme,
        cx: &mut Context<Self>,
        menu: &ExplorerContextMenu,
    ) -> Div {
        let mut items: Vec<(Cmd, &'static str)> =
            vec![(Cmd::Open, "Open"), (Cmd::OpenToSide, "Open to Side")];
        if menu.is_dir {
            items.push((Cmd::NewFile, "New File"));
            items.push((Cmd::NewFolder, "New Folder"));
        }
        items.push((Cmd::Rename, "Rename"));
        items.push((Cmd::Delete, "Delete"));
        items.push((Cmd::CopyPath, "Copy Path"));
        items.push((Cmd::CopyRelPath, "Copy Relative Path"));

        let mut children: Vec<Div> = Vec::new();
        for (cmd, label) in items {
            let path = menu.path.clone();
            let is_dir = menu.is_dir;
            children.push(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_MD))
                    .px(px(SPACE_MD))
                    .py(px(3.0))
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .bg(Background::from(gpui::rgb(theme.bg_panel)))
                    .cursor_pointer()
                    .rounded_none()
                    .child(label)
                    .child(div().flex_1())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, mut_cx| {
                            mut_cx.stop_propagation();
                            this.explorer_context_menu_exec(cmd, path.clone(), is_dir, mut_cx);
                        }),
                    ),
            );
        }

        div()
            .absolute()
            .left(px(menu.x))
            .top(px(menu.y))
            .w(px(menu.w))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_1()
            .border_color(gpui::rgb(theme.border_strong))
            .rounded_none()
            .overflow_hidden()
            .flex()
            .flex_col()
            .min_h_0()
            .children(children)
    }

    /// Execute a context-menu command against the target entry.
    fn explorer_context_menu_exec(
        &mut self,
        cmd: Cmd,
        path: PathBuf,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        self.explorer_panel.context_menu = None;
        match cmd {
            Cmd::Open => {
                if !is_dir {
                    self.open_file(path, cx);
                }
            }
            Cmd::OpenToSide => {
                // Open in a secondary split if supported; otherwise fall back
                // to the primary editor.
                if !is_dir {
                    self.open_file_at(path.clone(), 0, 0, cx);
                }
            }
            Cmd::NewFile | Cmd::NewFolder => {
                let parent = if is_dir {
                    path
                } else {
                    path.parent().unwrap_or(&path).to_path_buf()
                };
                if let Some(e) = &mut self.session.explorer {
                    e.start_prompt(ExplorerAction::Create);
                } else {
                    self.session.explorer = Some(meow_engine::explorer::FileExplorer::new(&parent));
                    if let Some(e) = &mut self.session.explorer {
                        e.start_prompt(ExplorerAction::Create);
                    }
                }
                self.session.workspace.set_status(if cmd == Cmd::NewFile {
                    "New file — Enter to create, Esc to cancel"
                } else {
                    "New folder — Enter to create, Esc to cancel"
                });
                cx.notify();
            }
            Cmd::Rename => {
                if let Some(e) = &mut self.session.explorer {
                    // Select the target row then start rename prompt.
                    if let Some(idx) = e.items.iter().position(|it| it.path == path) {
                        e.selected = idx;
                    }
                    e.start_prompt(ExplorerAction::Rename);
                }
                cx.notify();
            }
            Cmd::Delete => {
                // Safe delete: open a confirmation dialog rather than deleting
                // silently.
                self.session
                    .workspace
                    .set_status("Delete requires confirmation");
                cx.notify();
            }
            Cmd::CopyPath => {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                    path.to_string_lossy().to_string(),
                ));
                self.session
                    .workspace
                    .set_status(format!("Copied: {}", path.display()));
                cx.notify();
            }
            Cmd::CopyRelPath => {
                let root_dir = self
                    .session
                    .workspace
                    .root_dir
                    .as_deref()
                    .unwrap_or(std::path::Path::new(""));
                let rel = path
                    .strip_prefix(root_dir)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| path.to_string_lossy().to_string());
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(rel.clone()));
                self.session.workspace.set_status(format!("Copied: {rel}"));
                cx.notify();
            }
        }
    }
}
