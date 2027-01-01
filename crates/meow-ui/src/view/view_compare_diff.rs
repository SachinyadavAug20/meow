//! `compare_texts` — compute a unified diff between the active buffer's text
//! and another text source, opening it in the read-only diff viewer.
//!
//! Extracted from `view_palette_actions.rs` to keep that file under the LOC
//! cap.

use crate::git_diff_view::render_diff_view;
use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::{CompareDiff, EditorView};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use meow_engine::git_diff::unified_diff_text;

/// Compare the active buffer's `current` text against `other`, computing a
/// unified diff and opening it in the read-only diff viewer.
pub(crate) fn compare_texts(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    current: String,
    other: String,
    label: &str,
) {
    if current == other {
        view.push_toast(crate::toast::ToastKind::Info, "No differences found", cx);
        return;
    }
    view.compare_diff = Some(CompareDiff {
        title: format!("Diff: {label}"),
        diff: unified_diff_text(
            &current,
            &other,
            &format!("{label} (current)"),
            &format!("{label} (compare)"),
        ),
    });
    cx.notify();
}

/// Handle the "Diff: Compare ..." palette commands. Returns `true` if `id`
/// was a diff command that was handled.
pub(crate) fn handle_diff_commands(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    id: &str,
) -> bool {
    match id {
        "diff.compare-clipboard" => {
            if let (Some(buf), Some(item)) = (view.get_buffer(), cx.read_from_clipboard())
                && let Some(clipboard) = item.text()
            {
                let current = buf.rope.to_string();
                let path = buf.path.as_deref().unwrap_or(std::path::Path::new(""));
                let label = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_string();
                compare_texts(view, cx, current, clipboard, &label);
            }
            true
        }
        "diff.compare-saved" => {
            if let Some(buf) = view.get_buffer()
                && let Some(path) = buf.path.as_deref()
                && let Ok(saved) = std::fs::read_to_string(path)
            {
                let current = buf.rope.to_string();
                let label = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_string();
                compare_texts(view, cx, current, saved, &label);
            }
            true
        }
        _ => false,
    }
}
impl EditorView {
    /// Read-only overlay rendering a unified diff (`cd.diff`) with a close
    /// button. Reuses the existing Unified diff viewer (`git_diff_view`).
    pub(crate) fn render_compare_diff(
        &mut self,
        cx: &mut Context<Self>,
        theme: &Theme,
        cd: &CompareDiff,
    ) -> Div {
        let close = cx.listener(move |this, _, _, mut_cx| {
            this.compare_diff = None;
            mut_cx.notify();
        });
        div()
            .absolute()
            .inset_0()
            .size_full()
            .bg(Background::from(gpui::rgb(theme.bg_app)))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(30.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_MD))
                    .px(px(SPACE_MD))
                    .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                    .border_b_1()
                    .border_color(gpui::rgb(theme.border_subtle))
                    .text_size(px(TEXT_CHROME))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(cd.title.clone())
                    .child(div().flex_1())
                    .child(
                        div()
                            .h(px(20.0))
                            .w(px(20.0))
                            .flex_shrink_0()
                            .rounded_none()
                            .border_1()
                            .border_color(gpui::rgb(theme.border_subtle))
                            .bg(gpui::transparent_black())
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_xs()
                            .text_color(gpui::rgb(theme.fg_primary))
                            .child("✕")
                            .on_mouse_down(MouseButton::Left, close),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(render_diff_view(&cd.diff, theme, false, f32::INFINITY)),
            )
    }
}
