//! Breadcrumbs bar — compact 22px path + enclosing-symbol strip rendered
//! directly beneath the tab bar inside the active editor column.
//!
//! Pure presentation over [`crate::view::EditorView`] state plus the
//! pure-Rust [`crate::meow_core::breadcrumbs`] resolver. Zero animation, all
//! `0px` corners per the sharp grid.

use crate::view::view_zen;
use crate::{icons::chevron_right_icon, theme::Theme, tokens::*, view::EditorView};
use gpui::{
    Background, ClipboardItem, Context, Div, FontWeight, InteractiveElement, MouseButton,
    ParentElement, Styled, div, px,
};

/// Height of the breadcrumbs bar (22px, per the sharp grid).
pub(crate) const BREADCRUMBS_BAR_H: f32 = 22.0;

/// Compute the breadcrumbs bar height respecting Zen Mode, home screen,
/// `show_breadcrumbs`, and whether a file path is available.
pub(crate) fn breadcrumb_height(view: &EditorView) -> f32 {
    if view_zen::zen_active(view) {
        return 0.0;
    }
    if view.session.workspace.home_screen {
        return 0.0;
    }
    if !view.show_breadcrumbs {
        return 0.0;
    }
    let has_path = view
        .session
        .workspace
        .active_buffer()
        .and_then(|b| b.path.as_deref())
        .is_some();
    if has_path { BREADCRUMBS_BAR_H } else { 0.0 }
}

/// Render the breadcrumbs bar beneath the tab bar.
///
/// Hidden when Zen Mode is active, on the Home/Welcome view, when no file tab
/// is open, or when `show_breadcrumbs` is off.
pub(crate) fn render_breadcrumbs_bar(
    view: &EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    if view_zen::zen_active(view) {
        return div();
    }
    if view.session.workspace.home_screen {
        return div();
    }
    if !view.show_breadcrumbs {
        return div();
    }
    let Some(buf) = view.session.workspace.active_buffer() else {
        return div();
    };
    let Some(path) = buf.path.as_deref() else {
        return div();
    };

    let rel_path = path_to_workspace_relative(path, &view.session.workspace);
    let mut segments = meow_core::breadcrumbs::path_segments(&rel_path);
    // Collapse leading/middle directory segments on narrow panes so the active
    // filename and enclosing symbol always stay visible.
    let max_chars = (view.viewport_w / 7.0).floor() as usize;
    segments = crate::responsive::truncate_breadcrumbs(&segments, max_chars);

    let cursor_line = buf.cursor_position().line;
    let language = buf.language;
    let text: String = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    let symbol = meow_core::breadcrumbs::find_enclosing_symbol(&text, language, cursor_line);

    let mut bar = div()
        .h(px(BREADCRUMBS_BAR_H))
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .items_center()
        .pl(px(10.0))
        .pr(px(10.0))
        .text_size(px(TEXT_CHROME))
        .font_family(theme.code_font.clone())
        .text_color(gpui::rgb(theme.fg_muted))
        .overflow_hidden();

    // Path segments: dir › subdir › file.rs
    if !segments.is_empty() {
        let last = segments.len() - 1;
        let mut accumulated: Vec<&str> = Vec::new();
        for (i, seg) in segments.iter().enumerate() {
            if i > 0 {
                bar = bar.child(
                    div()
                        .w(px(ICON_XS))
                        .h(px(ICON_XS))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .child(chevron_right_icon(ICON_XS, theme.fg_muted)),
                );
            }
            accumulated.push(seg);
            let parent_path = accumulated.join("/");
            if i == last {
                // Filename: clickable, copies the relative path.
                bar = bar.child(
                    div()
                        .text_color(gpui::rgb(theme.fg_primary))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .hover(|s| s.text_color(gpui::rgb(theme.accent)))
                        .child(seg.clone())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                let Some(buf) = this.session.workspace.active_buffer() else {
                                    return;
                                };
                                let Some(path) = buf.path.as_deref() else {
                                    return;
                                };
                                let rel = path_to_workspace_relative(path, &this.session.workspace);
                                mut_cx.write_to_clipboard(ClipboardItem::new_string(rel.clone()));
                                this.session
                                    .workspace
                                    .set_status(format!("Copied path: {rel}"));
                                this.push_toast(
                                    crate::toast::ToastKind::Info,
                                    format!("Copied path: {rel}"),
                                    mut_cx,
                                );
                                mut_cx.notify();
                            }),
                        ),
                );
            } else {
                // Parent directory: clickable — copies the path up to this
                // folder and reveals it in the explorer / Quick Open.
                bar = bar.child(
                    div()
                        .text_color(gpui::rgb(theme.accent))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
                        .child(seg.clone())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                mut_cx.write_to_clipboard(ClipboardItem::new_string(
                                    parent_path.clone(),
                                ));
                                this.session
                                    .workspace
                                    .set_status(format!("Copied path: {parent_path}"));
                                this.push_toast(
                                    crate::toast::ToastKind::Info,
                                    format!("Copied path: {parent_path}"),
                                    mut_cx,
                                );
                                mut_cx.notify();
                            }),
                        ),
                );
            }
        }
    }

    // Enclosing symbol: › [kind] symbol_name
    if let Some(sym) = symbol {
        bar = bar.child(
            div()
                .w(px(ICON_XS))
                .h(px(ICON_XS))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(chevron_right_icon(ICON_XS, theme.fg_muted)),
        );
        bar = bar.child(
            div()
                .text_color(gpui::rgb(theme.accent))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
                .child(format!("[{}] {}", sym.kind, sym.name))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        open_go_to_symbol(this, mut_cx);
                        mut_cx.notify();
                    }),
                ),
        );
    }

    bar
}

/// Resolve `path` to a workspace-relative path string.
fn path_to_workspace_relative(
    path: &std::path::Path,
    workspace: &meow_engine::workspace::Workspace,
) -> String {
    let abs_buf = if path.is_relative() {
        std::env::current_dir()
            .ok()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|| path.to_path_buf())
    } else {
        path.to_path_buf()
    };
    if let Some(root_dir) = workspace.root_dir.as_deref() {
        let abs_root = if root_dir.is_relative() {
            std::env::current_dir()
                .ok()
                .map(|cwd| cwd.join(root_dir))
                .unwrap_or_else(|| root_dir.to_path_buf())
        } else {
            root_dir.to_path_buf()
        };
        if let Ok(rel) = abs_buf.strip_prefix(&abs_root) {
            return rel
                .components()
                .filter_map(|c| c.as_os_str().to_str())
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .join("/");
        }
    }
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string()
}

/// Open the Go-to-Symbol sheet for the active buffer.
fn open_go_to_symbol(view: &mut EditorView, cx: &mut Context<EditorView>) {
    if view.session.workspace.active_buffer().is_none() {
        return;
    }
    view.symbol_picker.open = true;
    view.symbol_picker.query.clear();
    view.symbol_picker.selected = 0;
    view.symbol_picker.items = view
        .get_buffer()
        .map(|buf| {
            let text: String = (0..buf.line_count())
                .filter_map(|l| buf.line_str(l))
                .collect::<Vec<_>>()
                .join("\n");
            meow_core::symbols::extract_symbols(&text, buf.language)
        })
        .unwrap_or_default();
    view.focus_stack.push(crate::focus_stack::UiLayer::Modal(
        crate::focus_stack::ModalKind::Symbols,
    ));
    cx.notify();
}
