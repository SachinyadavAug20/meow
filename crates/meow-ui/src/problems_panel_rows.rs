//! Problems panel single diagnostic row rendering.
//!
//! Extracted from `problems_panel.rs` to keep both files under the 300 LOC
//! cap.

use crate::view::view_nav_history::push_jump;
use crate::{
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_core::Position;
use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};

/// Render a single diagnostic row.
pub(crate) fn render_problem_row(
    view: &mut EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    root_dir: &std::path::Path,
    path: &std::path::Path,
    diag: &EngineDiagnostic,
) -> Div {
    let (severity_label, severity_color) = match diag.severity {
        DiagnosticSeverity::Error => ("ERR", theme.error),
        DiagnosticSeverity::Warning => ("WARN", theme.warning),
        DiagnosticSeverity::Info => ("INFO", theme.accent),
        DiagnosticSeverity::Hint => ("HINT", theme.fg_muted),
    };

    let rel = view.workspace_relative_path(root_dir, path);
    let message = {
        let m = diag.message.trim();
        if m.chars().count() > 160 {
            format!("{}…", m.chars().take(160).collect::<String>())
        } else {
            m.to_string()
        }
    };
    let location = format!("{rel}:{}:{}", diag.line + 1, diag.start_col + 1);

    let jump_path = path.to_path_buf();
    let fix_path = jump_path.clone();
    let jump_line = diag.line;
    let jump_col = diag.start_col;
    let jump_message = message.clone();

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(SPACE_MD))
        .px(px(SPACE_MD))
        .py(px(4.0))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_primary))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .cursor_pointer()
        .child(
            div()
                .flex_shrink_0()
                .h(px(16.0))
                .flex()
                .items_center()
                .justify_center()
                .px(px(4.0))
                .text_size(px(TEXT_MICRO))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(theme.accent_fg()))
                .bg(Background::from(gpui::rgb(severity_color)))
                .rounded_none()
                .child(severity_label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(message),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_muted))
                .child(location),
        )
        .child(
            div()
                .flex_shrink_0()
                .h(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .px(px(SPACE_MD))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .border_1()
                .border_color(gpui::rgb(theme.border_strong))
                .rounded_none()
                .cursor_pointer()
                .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
                .child("Fix with Luna")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        this.apply_fix_with_luna(
                            &fix_path,
                            jump_line,
                            jump_col,
                            &jump_message,
                            mut_cx,
                        );
                    }),
                ),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                push_jump(
                    this,
                    &jump_path,
                    Position {
                        line: jump_line,
                        col: jump_col,
                    },
                );
                this.open_file_at(jump_path.clone(), jump_line, jump_col, mut_cx);
                this.sync_scroll(jump_line);
                mut_cx.notify();
            }),
        )
}
