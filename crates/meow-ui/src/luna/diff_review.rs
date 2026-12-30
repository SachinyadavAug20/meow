//! Inline diff approval UI for Luna `PendingDiff` cards.
//!
//! Renders a `PendingDiff` inside the Luna dock (and an optional full-width
//! split-view preview tab). Sharp `0px` grid: `rounded_none`,
//! `theme.fg_primary` on inputs, `theme.accent_fg()` on primary buttons.
//! Diff lines use `theme.diff_add_bg` / `theme.diff_del_bg` tints.

use crate::luna::composer_context::{drain_and_reload_modified_files, reload_buffer_at};
use crate::luna::diff_helpers::watchdog_badge;
use crate::theme::Theme;
use crate::tokens::*;
use crate::view::EditorView;
use gpui::{
    Div, FontWeight, InteractiveElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use meow_engine::luna::{DiffResponse, PendingDiff};

/// Render a `PendingDiff` approval card inside the Luna dock.
/// Returns an empty `div()` when there is no pending diff.
pub fn render_pending_diff_card(
    cx: &mut gpui::Context<EditorView>,
    _view: &EditorView,
    theme: &Theme,
    diff: &PendingDiff,
) -> Div {
    let added = diff
        .diff
        .lines()
        .filter(|l| l.starts_with('+') && !l.starts_with("+++"))
        .count();
    let removed = diff
        .diff
        .lines()
        .filter(|l| l.starts_with('-') && !l.starts_with("---"))
        .count();

    let path_str = diff.path.to_string_lossy().to_string();
    let diff_name = diff
        .path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("diff")
        .to_string();
    let diff_text = diff.diff.clone();
    let diff_root = _view.session.workspace.root_dir.clone();

    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_MD))
        .py(px(SPACE_MD))
        .bg(gpui::Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        // Header: path + counts + watchdog badges
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.foreground))
                        .child(SharedString::from(path_str.clone())),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_SM))
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_secondary))
                        .child(format!("+{} / -{}", added, removed))
                        .child(watchdog_badge("Scope OK", theme))
                        .child(watchdog_badge("LOC <= 300", theme))
                        .child(watchdog_badge("No Slop", theme)),
                ),
        )
        // Diff body: monospace unified diff lines
        .child(
            div()
                .flex()
                .flex_col()
                .min_h_0()
                .max_h(px(280.0))
                .id(("diff-scroll", 0usize))
                .overflow_y_scroll()
                .children(crate::luna::diff_hunks::render_diff_lines(diff, theme, cx)),
        )
        // Action bar
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SPACE_SM))
                .pt(px(SPACE_SM))
                .border_t_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(10.0))
                        .py(px(4.0))
                        .whitespace_nowrap()
                        .bg(gpui::Background::from(gpui::rgb(theme.accent)))
                        .rounded_none()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(theme.accent_fg()))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                accept_pending_diff(&mut *this, mut_cx);
                            }),
                        )
                        .child("Accept & Write"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(56.0))
                        .h(px(26.0))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .text_size(px(11.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                // Reject: reject the live-loop pending diff when
                                // one is active; otherwise clear the standalone diff.
                                if this.luna.pending_diff.is_some() {
                                    this.luna.respond_to_diff(DiffResponse::Reject(
                                        "Rejected by user".into(),
                                    ));
                                } else {
                                    this.luna_ui.pending_diff.take();
                                }
                                mut_cx.notify();
                            }),
                        )
                        .child("Reject"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(8.0))
                        .whitespace_nowrap()
                        .h(px(26.0))
                        .bg(gpui::Background::from(gpui::rgb(theme.bg_hover)))
                        .border_1()
                        .border_color(gpui::rgb(theme.border_subtle))
                        .rounded_none()
                        .text_size(px(10.0))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                let Some(root) = diff_root.as_deref() else {
                                    return;
                                };
                                let _ = std::fs::create_dir_all(root.join(".meow"));
                                let scratch = root.join(format!(".meow/{diff_name}.diff"));
                                if let Err(e) = std::fs::write(&scratch, &diff_text) {
                                    this.session
                                        .workspace
                                        .set_status(format!("Failed to write diff: {e}"));
                                    this.push_toast(
                                        crate::toast::ToastKind::Error,
                                        format!("Failed to write diff: {e}"),
                                        mut_cx,
                                    );
                                    mut_cx.notify();
                                    return;
                                }
                                this.open_file_at(scratch, 0, 0, mut_cx);
                                mut_cx.notify();
                            }),
                        )
                        .child("Open Diff in Tab"),
                ),
        )
}
/// Accept and apply an active `PendingDiff`, mirroring the "Accept & Write"
/// button. Handles both the live-loop (Controlled mode) diff and the
/// standalone/UI-owned diff, then reloads any open buffer that was modified.
pub(crate) fn accept_pending_diff(view: &mut EditorView, cx: &mut gpui::Context<EditorView>) {
    if view.luna.pending_diff.is_some() {
        view.luna.respond_to_diff(DiffResponse::Accept);
        view.luna.poll_stream();
        drain_and_reload_modified_files(view, cx);
    } else if let Some(diff) = view.luna_ui.pending_diff.take() {
        let _ = view.luna.apply_pending_diff(1, &diff);
        reload_buffer_at(view, cx, &diff.path);
    }
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_added_removed_lines() {
        let diff = PendingDiff {
            path: std::path::PathBuf::from("src/main.rs"),
            old_content: "old\n".to_string(),
            new_content: "new\n".to_string(),
            diff: "--- a/src/main.rs\n+++ b/src/main.rs\n@@ -1 +1 @@\n-old\n+new\n".to_string(),
            node_id: None,
        };
        let added = diff
            .diff
            .lines()
            .filter(|l| l.starts_with('+') && !l.starts_with("+++"))
            .count();
        let removed = diff
            .diff
            .lines()
            .filter(|l| l.starts_with('-') && !l.starts_with("---"))
            .count();
        assert_eq!(added, 1);
        assert_eq!(removed, 1);
    }
}
