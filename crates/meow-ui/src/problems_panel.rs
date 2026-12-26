//! Problems tab for the bottom drawer (`Ctrl+Shift+M`).
//!
//! Lists every active LSP diagnostic across the open buffers, sorted by
//! severity (Error → Warning → Info → Hint) then file path then line. Each
//! row jumps to the diagnostic on click and carries a 1-click "Fix with
//! Luna" button that attaches a `Diag` + `Sel` context pill and launches
//! Luna in Controlled mode. Sharp `0px` grid throughout.

use crate::{
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
    view_nav_history::push_jump,
};
use gpui::prelude::*;
use gpui::{Background, Context, Div, FontWeight, MouseButton, div, px};
use meow_core::Position;
use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
use std::path::PathBuf;

impl EditorView {
    /// Render the Problems tab content: all active LSP diagnostics across
    /// open buffers.
    pub(crate) fn render_problems_panel(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let root_dir = self.session.workspace.root_dir.clone().unwrap_or_default();

        // Collect (path, diagnostic) pairs for open buffers that have diagnostics.
        let mut items: Vec<(PathBuf, EngineDiagnostic)> = Vec::new();
        for buf in self.session.workspace.buffers.iter() {
            let Some(path) = buf.path.clone() else {
                continue;
            };
            for d in self.session.lsp_state.diagnostics_for(&path) {
                items.push((path.clone(), d.clone()));
            }
        }

        // Sort: severity (Error first), then path, then line.
        items.sort_by(|a, b| {
            let sa = a.1.severity as u8;
            let sb = b.1.severity as u8;
            sb.cmp(&sa)
                .then_with(|| a.0.cmp(&b.0))
                .then_with(|| a.1.line.cmp(&b.1.line))
        });

        let rows: Vec<Div> = items
            .iter()
            .map(|(path, diag)| self.render_problem_row(theme, cx, &root_dir, path, diag))
            .collect();

        let body = if rows.is_empty() {
            div()
                .id("problems-empty")
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .flex_1()
                .min_h_0()
                .p(px(SPACE_MD))
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_muted))
                .child("No problems detected in open files.")
        } else {
            div()
                .id("problems-list")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .bg(Background::from(gpui::rgb(theme.background)))
                .children(rows)
        };

        div().flex().flex_col().flex_1().min_h_0().child(body)
    }

    /// Render a single diagnostic row.
    fn render_problem_row(
        &mut self,
        theme: &Theme,
        cx: &mut Context<Self>,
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

        let rel = self.workspace_relative_path(root_dir, path);
        let message = {
            let m = diag.message.trim();
            if m.chars().count() > 160 {
                format!("{}…", m.chars().take(160).collect::<String>())
            } else {
                m.to_string()
            }
        };
        let location = format!("{}:{}:{}", rel, diag.line + 1, diag.start_col + 1);

        // Values copied out so the click listeners (which must be 'static)
        // don't borrow `path` / `self` across the render call.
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
                            // Stop propagation so the row's own jump handler
                            // does not also fire.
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

    /// Strip the workspace root prefix from `path`, falling back to the
    /// full path display when it is not under the root.
    fn workspace_relative_path(
        &self,
        root_dir: &std::path::Path,
        path: &std::path::Path,
    ) -> String {
        if let Ok(rel) = path.strip_prefix(root_dir) {
            rel.to_string_lossy().to_string()
        } else {
            path.to_string_lossy().to_string()
        }
    }
}
