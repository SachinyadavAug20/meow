use crate::icons::{chevron_right, render_file_icon};
use crate::theme::Theme;
use crate::tokens::BREADCRUMB_H;
use crate::view::EditorView;
use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Stateful,
    Styled, div, px,
};
use meow_core::buffer_kind::{BufferKind, PreviewMode};

/// Slim breadcrumb bar showing the relative path from workspace root.
/// Hidden on Home Screen / scratch / Tutor buffers with no file path.
/// Directory segments are clickable; clicking one opens the Explorer,
/// expands ancestor directories, and selects that folder.
pub fn render_breadcrumb(
    workspace: &meow_engine::workspace::Workspace,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let active_path = workspace.active_buffer().and_then(|b| b.path.as_deref());

    // Hide entirely on Home Screen / scratch / Tutor buffers with no file path.
    let Some(active_path) = active_path else {
        return div();
    };

    // Resolve the buffer path to an absolute path so `strip_prefix` against the
    // workspace root works whether the stored path is relative
    // (`crates/meow-ui/src/view.rs`) or absolute (`/home/.../view.rs`).
    let abs_buf = if active_path.is_relative() {
        std::env::current_dir()
            .ok()
            .map(|cwd| cwd.join(active_path))
            .unwrap_or_else(|| active_path.to_path_buf())
    } else {
        active_path.to_path_buf()
    };
    // When a workspace root is known, render clickable directory segments plus
    // the file name. Otherwise (file opened directly, no root) show just the
    // file name so the breadcrumb bar — and the preview pill — still appear.
    let mut bar = div()
        .h(px(BREADCRUMB_H))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_size(px(12.0))
        .text_color(gpui::rgb(theme.fg_muted))
        .child(render_file_icon(
            active_path.to_str().unwrap_or("file"),
            13.0,
            false,
            theme,
        ));

    let root_dir = workspace.root_dir.as_deref();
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

            // Build cumulative paths for each component (root + comp[0..=i]).
            let mut cumulative: Vec<std::path::PathBuf> = Vec::with_capacity(n);
            let mut cur = abs_root.clone();
            for comp in &components {
                cur = cur.join(comp);
                cumulative.push(cur.clone());
            }

            if n == 0 {
                // File is at workspace root — show just the file name.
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
                // Render directory segments (0..n-1) as clickable buttons, then
                // the file name (n-1) as plain text.
                for (i, comp) in components.iter().enumerate() {
                    let label = comp.to_string_lossy().to_string();
                    if i < n - 1 {
                        // Directory segment — clickable.
                        let path = cumulative[i].clone();
                        bar = bar.child(
                            div()
                                .text_color(gpui::rgb(0x7E8AA2))
                                .font_weight(FontWeight::MEDIUM)
                                .cursor_pointer()
                                .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
                                .child(label)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, mut_cx| {
                                        this.reveal_breadcrumb_segment(&path, mut_cx);
                                        mut_cx.stop_propagation();
                                    }),
                                ),
                        );
                        bar = bar.child(chevron_right(12.0, theme.fg_muted));
                    } else {
                        // File name — not clickable.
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
            // Buffer not under workspace root: show just the file name.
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
        // No workspace root: show just the file name.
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

    // Preview toggle pill for Markdown / Mermaid / SVG buffers ([Code |
    // Preview | Split]). The breadcrumb bar is the *only* place that shows this
    // pill; raster image buffers show only the zoom/bg toolbar instead.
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
    let mode_pill = if show_preview {
        Some(
            // Segmented control track: one shared rounded track containing all
            // three mode pills. Active segment gets the solid accent fill;
            // inactive segments are transparent with hover lift.
            div()
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .rounded_none()
                .px(px(2.0))
                .flex()
                .items_center()
                .gap(px(2.0))
                .child(segmented_pill(
                    cx,
                    theme,
                    "breadcrumb-pill-code",
                    "Code",
                    mode == PreviewMode::Code,
                    |v, cx| {
                        v.set_preview_mode(PreviewMode::Code, cx);
                    },
                ))
                .child(segmented_pill(
                    cx,
                    theme,
                    "breadcrumb-pill-preview",
                    "Preview",
                    mode == PreviewMode::Preview,
                    |v, cx| {
                        v.set_preview_mode(PreviewMode::Preview, cx);
                    },
                ))
                .child(segmented_pill(
                    cx,
                    theme,
                    "breadcrumb-pill-split",
                    "Split",
                    mode == PreviewMode::Split,
                    |v, cx| {
                        v.set_preview_mode(PreviewMode::Split, cx);
                    },
                )),
        )
    } else {
        None
    };

    // `justify_between()`: path segments on the left, mode pill on the right.
    // The left path container must not expand past the window width (long
    // paths would clip the right-side pill). The pill is `.flex_shrink_0()`
    // so [Code | Preview | Split] is ALWAYS 100% visible.
    div()
        .h(px(BREADCRUMB_H))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .justify_between()
        .pl(px(12.0))
        .pr(px(12.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child(div().flex_1().min_w_0().overflow_hidden().child(bar))
        .child(mode_pill.unwrap_or_else(|| div()).flex_shrink_0())
}

fn segmented_pill<F>(
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    label: &str,
    active: bool,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .id(id)
        .h(px(20.0))
        .px(px(8.0))
        .py(px(2.0))
        .rounded_none()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .cursor_pointer()
        .child(label.clone())
        .text_color(if active {
            gpui::rgb(theme.accent_fg())
        } else {
            gpui::rgb(theme.fg_muted)
        })
        .when(active, |this| {
            // Active segment: solid accent fill with high-contrast ink.
            this.bg(Background::from(gpui::rgb(theme.accent)))
        })
        .when(!active, |this| {
            // Inactive segment: transparent, hover lifts to bg_hover + primary text.
            this.hover(|s| {
                s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .text_color(gpui::rgb(theme.fg_primary))
            })
        });
    btn = btn.on_mouse_down(
        MouseButton::Left,
        cx.listener(move |this, _, _, mut_cx| {
            on_click(this, mut_cx);
            mut_cx.stop_propagation();
            mut_cx.notify();
        }),
    );
    btn
}
