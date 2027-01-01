//! Disk-change conflict banner rendered at the top of the editor pane when the
//! active buffer has unsaved edits and the file changed on disk.
//!
//! Never overwrites user work: the user must choose Reload from Disk, Compare
//! Diff, or Keep Local.

use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;
use crate::view::view_compare_diff::compare_texts;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

impl EditorView {
    /// Render a crisp warning banner at the top of the editor pane when the
    /// active buffer has unsaved edits and the file changed on disk.
    /// Returns `None` when no conflict is active.
    pub(crate) fn render_disk_conflict_banner(
        &mut self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let buf = self.get_buffer()?;
        if !buf.disk_conflict {
            return None;
        }
        let filename = buf.title().to_string();
        let path = buf.path.clone()?;
        let path_reload = path.clone();
        let path_compare = path.clone();
        let path_keep = path.clone();
        let filename_compare = filename.clone();

        let reload = cx.listener(move |this, _, _, mut_cx| {
            let reloaded = match meow_core::Buffer::from_file(&path_reload) {
                Ok(r) => r,
                Err(_) => {
                    this.session
                        .workspace
                        .set_status("Failed to reload from disk".to_string());
                    mut_cx.notify();
                    return;
                }
            };
            if let Some(pos) = this
                .session
                .workspace
                .buffers
                .iter()
                .position(|b| b.path == Some(path_reload.clone()))
            {
                {
                    let b = &mut this.session.workspace.buffers[pos];
                    *b = reloaded;
                    b.dirty = false;
                    b.disk_conflict = false;
                    b.saved_revision = b.revision;
                    b.cursor = b.clamp_pos(b.cursor, true);
                }
                this.session.workspace.clamp_scroll_for_active_buffer();
            }
            mut_cx.notify();
        });
        let compare = cx.listener(move |this, _, _, mut_cx| {
            let disk = std::fs::read_to_string(&path_compare).unwrap_or_default();
            let current = this
                .session
                .workspace
                .buffers
                .iter()
                .find(|b| b.path == Some(path_compare.clone()))
                .map(|b| b.rope.to_string())
                .unwrap_or_default();
            compare_texts(this, mut_cx, current, disk, &filename_compare);
            mut_cx.notify();
        });
        let keep = cx.listener(move |this, _, _, mut_cx| {
            let p = path_keep.clone();
            if let Some(b) = this
                .session
                .workspace
                .buffers
                .iter_mut()
                .find(|b| b.path.as_ref() == Some(&p))
            {
                b.disk_conflict = false;
            }
            mut_cx.notify();
        });

        Some(
            div()
                .h(px(30.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(SPACE_MD))
                .px(px(SPACE_MD))
                .bg(Background::from(gpui::rgb(theme.warning)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_strong))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(format!("File changed on disk: {filename}"))
                .child(div().flex_1())
                .child(
                    div()
                        .h(px(20.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(SPACE_MD))
                        .text_size(px(TEXT_CHROME))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .rounded_none()
                        .cursor_pointer()
                        .child("Reload from Disk")
                        .on_mouse_down(MouseButton::Left, reload),
                )
                .child(
                    div()
                        .h(px(20.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(SPACE_MD))
                        .text_size(px(TEXT_CHROME))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .rounded_none()
                        .cursor_pointer()
                        .child("Compare Diff")
                        .on_mouse_down(MouseButton::Left, compare),
                )
                .child(
                    div()
                        .h(px(20.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(SPACE_MD))
                        .text_size(px(TEXT_CHROME))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .bg(Background::from(gpui::rgb(theme.bg_panel)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_strong))
                        .rounded_none()
                        .cursor_pointer()
                        .child("Keep Local")
                        .on_mouse_down(MouseButton::Left, keep),
                ),
        )
    }
}
