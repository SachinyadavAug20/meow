//! Problems tab for the bottom drawer (`Ctrl+Shift+M`).
//!
//! Lists every active LSP diagnostic across the open buffers, filtered by
//! severity (`All` / `Errors` / `Warnings` / `Info`) and an optional compact
//! text substring filter (matched case-insensitively against path, message,
//! and code). Results are grouped by file. Row and header rendering live in
//! [`crate::problems_panel_rows`] and [`crate::problems_panel_header`].

use crate::{
    problems_panel_header::{
        render_problems_empty, render_problems_file_header, render_problems_header,
    },
    problems_panel_rows::render_problem_row,
    theme::Theme,
    view::EditorView,
};
use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};
use meow_engine::lsp_diagnostics::EngineDiagnostic;
use std::path::PathBuf;

#[path = "problems_filter.rs"]
mod filter;

pub use self::filter::{
    ProblemGroup, ProblemsFilter, SeverityFilter, counts_by_severity, group_by_file,
};

impl EditorView {
    /// Strip the workspace root prefix from `path`, falling back to the full
    /// path display when it is not under the root.
    pub(crate) fn workspace_relative_path(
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

    /// Render the Problems tab content: severity + text filter header, then
    /// the filtered, file-grouped diagnostic list, or a compact empty state.
    pub(crate) fn render_problems_panel(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let filter = &self.problems_filter;
        let root_dir = self.session.workspace.root_dir.clone().unwrap_or_default();

        let mut items: Vec<(PathBuf, EngineDiagnostic)> = Vec::new();
        for buf in self.session.workspace.buffers.iter() {
            let Some(path) = buf.path.clone() else {
                continue;
            };
            for d in self.session.lsp_state.diagnostics_for(&path) {
                items.push((path.clone(), d.clone()));
            }
        }

        let groups = group_by_file(&items, filter);
        let (errors, warnings, infos, hints) = counts_by_severity(&items);

        let header = render_problems_header(cx, theme, filter, errors, warnings, infos, hints);

        let body = div()
            .flex_1()
            .min_h_0()
            .id("problems-body")
            .overflow_y_scroll()
            .bg(Background::from(gpui::rgb(theme.background)))
            .child(if groups.is_empty() {
                render_problems_empty(theme)
            } else {
                let rows: Vec<Div> = groups
                    .iter()
                    .flat_map(|group| {
                        let mut g: Vec<Div> = vec![render_problems_file_header(theme, group)];
                        for diag in &group.diagnostics {
                            g.push(render_problem_row(
                                self,
                                cx,
                                theme,
                                &root_dir,
                                &group.path,
                                diag,
                            ));
                        }
                        g
                    })
                    .collect();
                div().flex_1().min_h_0().children(rows)
            });

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(header)
            .child(body)
    }

    /// Handle keyboard input for the Problems drawer text filter.
    pub(crate) fn handle_problems_filter_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        match key {
            "backspace" => {
                self.problems_filter.text.pop();
                cx.notify();
                true
            }
            "escape" => false,
            _ if !keystroke.modifiers.control && !keystroke.modifiers.alt => {
                let text = keystroke
                    .key_char
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .or_else(|| (key.len() == 1).then_some(key));
                if let Some(t) = text {
                    for c in t.chars().filter(|c| !c.is_control()) {
                        self.problems_filter.text.push(c);
                    }
                    cx.notify();
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}
