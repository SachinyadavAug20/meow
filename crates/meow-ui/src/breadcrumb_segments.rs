//! Breadcrumb path segments — clickable directory segments + final filename,
//! extracted from `breadcrumb.rs` to stay under the 300 LOC cap.
//!
//! All typography and spacing comes from [`crate::tokens`].

use crate::icons::chevron_right_icon;
use crate::theme::Theme;
use crate::tokens::{ICON_MD, ICON_SM, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_core::buffer_kind::{BufferKind, PreviewMode};
use meow_engine::workspace::Workspace;

/// Render the leading file icon + clickable path segments inside the breadcrumb
/// bar. Returns the inner `Div` (path content), whether the preview pill should
/// be shown, and the current preview mode.
pub fn render_breadcrumb_segments(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> (Div, bool, PreviewMode) {
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());
    let Some(active_path) = active_path else {
        return (div(), false, PreviewMode::Code);
    };

    let abs_buf = if active_path.is_relative() {
        std::env::current_dir()
            .ok()
            .map(|cwd| cwd.join(active_path))
            .unwrap_or_else(|| active_path.to_path_buf())
    } else {
        active_path.to_path_buf()
    };

    let root_dir = workspace.root_dir.as_deref();
    let mut bar = div()
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_size(px(TEXT_CHROME))
        .child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(crate::icons::render_file_icon(
                    active_path.to_str().unwrap_or("file"),
                    ICON_SM,
                    false,
                    theme,
                )),
        );

    if let Some(root_dir) = root_dir {
        let abs_root = if root_dir.is_relative() {
            std::env::current_dir()
                .ok()
                .map(|cwd| cwd.join(root_dir))
                .unwrap_or_else(|| root_dir.to_path_buf())
        } else {
            root_dir.to_path_buf()
        };
        if let Ok(relative) = abs_buf.strip_prefix(&abs_root) {
            let components: Vec<&std::ffi::OsStr> = relative
                .components()
                .filter_map(|c| c.as_os_str().to_str())
                .map(std::ffi::OsStr::new)
                .collect();

            let n = components.len();
            let mut cumulative: Vec<std::path::PathBuf> = Vec::with_capacity(n);
            let mut cur = abs_root.clone();
            for comp in &components {
                cur = cur.join(comp);
                cumulative.push(cur.clone());
            }

            if n == 0 {
                bar = bar.child(
                    div()
                        .text_color(gpui::rgb(theme.fg_primary))
                        .font_weight(FontWeight::MEDIUM)
                        .child(
                            active_path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("")
                                .to_string(),
                        ),
                );
            } else {
                for (i, comp) in components.iter().enumerate() {
                    let label = comp.to_string_lossy().to_string();
                    if i < n - 1 {
                        let path = cumulative[i].clone();
                        bar = bar.child(breadcrumb_segment(
                            cx,
                            theme,
                            &label,
                            true,
                            move |this, mut_cx| {
                                this.reveal_breadcrumb_segment(&path, mut_cx);
                                mut_cx.stop_propagation();
                            },
                        ));
                        bar = bar.child(
                            div()
                                .w(px(ICON_SM))
                                .h(px(ICON_SM))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .child(chevron_right_icon(ICON_SM, theme.fg_muted)),
                        );
                    } else {
                        bar = bar.child(
                            div()
                                .text_color(gpui::rgb(theme.fg_primary))
                                .font_weight(FontWeight::MEDIUM)
                                .child(label),
                        );
                    }
                }
            }
        } else {
            bar = bar.child(
                div()
                    .text_color(gpui::rgb(theme.fg_primary))
                    .font_weight(FontWeight::MEDIUM)
                    .child(
                        active_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("")
                            .to_string(),
                    ),
            );
        }
    } else {
        bar = bar.child(
            div()
                .text_color(gpui::rgb(theme.fg_primary))
                .font_weight(FontWeight::MEDIUM)
                .child(
                    active_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string(),
                ),
        );
    }

    let show_preview = workspace
        .active_buffer()
        .map(|b| {
            matches!(
                b.kind,
                BufferKind::Markdown | BufferKind::Mermaid | BufferKind::Svg
            )
        })
        .unwrap_or(false);
    let mode = workspace
        .active_buffer()
        .map(|b| b.preview_mode)
        .unwrap_or(PreviewMode::Code);

    (bar, show_preview, mode)
}

/// A single clickable breadcrumb directory segment.
pub(super) fn breadcrumb_segment<F>(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    label: &str,
    clickable: bool,
    on_click: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut gpui::Context<EditorView>) + 'static,
{
    let mut el = div()
        .text_color(gpui::rgb(theme.fg_muted))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
        .child(label.to_string());

    if clickable {
        el = el.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                on_click(this, mut_cx);
            }),
        );
    }
    el
}
