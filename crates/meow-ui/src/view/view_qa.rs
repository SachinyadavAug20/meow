#[path = "../qa_demo/mod.rs"]
pub mod qa_demo;

use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::Context;
use meow_core::{Mode, buffer_kind::PreviewMode};
use meow_engine::grep::LiveGrep;
use std::env;

impl EditorView {
    /// Apply a one-off QA action requested via the `MEOW_QA_ACTION` env var.
    ///
    /// Only active when `MEOW_QA_ACTION` is set; zero overhead in normal usage.
    pub(crate) fn apply_qa_action(&mut self, cx: &mut Context<Self>) {
        let Ok(action) = env::var("MEOW_QA_ACTION") else {
            return;
        };
        // Zero-external-server LSP & dialog QA fixtures (defined in
        // `view_qa_lsp.rs`). Handled here so they never reach the legacy match
        // arms below.
        if crate::view::view_qa_lsp_dispatch::apply_qa_lsp_action(self, &action, cx) {
            self.reconcile_focus_stack();
            cx.notify();
            return;
        }
        // Zero-external-server Luna dock QA fixtures (defined in
        // `view_qa_luna.rs`).
        if self.apply_qa_luna_action(&action, cx) {
            self.reconcile_focus_stack();
            cx.notify();
            return;
        }
        // Zero-external-server v0.2.0 feature QA fixtures (defined in
        // `view_qa_media.rs`).
        if crate::view::view_qa_media::apply_qa_media_action(&action, self, cx) {
            self.reconcile_focus_stack();
            cx.notify();
            return;
        }
        match action.as_str() {
            "explorer" => {
                self.session.workspace.toggle_sidebar();
            }
            "fuzzy" => {
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::FilePicker;
            }
            "grep" => {
                self.session.workspace.home_screen = false;
                self.session.vim.mode = Mode::LiveGrep;
                if self.session.grep.is_none() {
                    let root_dir = self
                        .session
                        .workspace
                        .root_dir
                        .as_deref()
                        .unwrap_or(std::path::Path::new(""));
                    self.session.grep = Some(LiveGrep::new(root_dir));
                }
                if let Some(g) = self.session.grep.as_mut() {
                    g.set_query("fn ".to_string());
                }
                let query = self
                    .session
                    .grep
                    .as_ref()
                    .map(|g| g.query.clone())
                    .unwrap_or_default();
                let root_dir = self.session.workspace.root_dir.clone().unwrap_or_default();
                cx.spawn(async move |this, cx| {
                    let grep = cx
                        .background_executor()
                        .spawn(async move {
                            let mut grep = LiveGrep::new(&root_dir);
                            grep.set_query(query);
                            grep.search();
                            grep
                        })
                        .await;
                    if let Some(view) = this.upgrade() {
                        view.update(cx, |view, cx| {
                            view.session.grep = Some(grep);
                            cx.notify();
                        })
                        .ok();
                    }
                })
                .detach();
            }
            "tutor" => {
                self.open_tutor_buffer(cx);
            }
            "theme_picker" => {
                self.session.workspace.home_screen = false;
                self.theme_picker_open(cx);
            }
            "command_palette" => {
                self.session.workspace.home_screen = false;
                self.palette_open(cx);
            }
            "light_theme" => {
                self.session.workspace.home_screen = false;
                self.theme_engine.switch("github-light");
                self.theme = self.theme_engine.current_theme().clone();
                cx.notify();
            }
            "visual_line" => {
                self.session.vim.mode = Mode::VisualLine;
                if let Some(buf) = self.session.workspace.active_buffer() {
                    let pos = buf.cursor_position();
                    let start = meow_core::Position {
                        line: pos.line,
                        col: 0,
                    };
                    let end_line = (pos.line + 6).min(buf.line_count().saturating_sub(1));
                    let end_col = if end_line < buf.line_count() {
                        0
                    } else {
                        buf.line_len(end_line).unwrap_or(0)
                    };
                    self.session.selection = meow_core::Selection::new(
                        start,
                        meow_core::Position {
                            line: end_line,
                            col: end_col,
                        },
                    );
                    if let Some(b) = self.session.workspace.active_buffer_mut() {
                        b.set_cursor_position(meow_core::Position {
                            line: end_line,
                            col: end_col,
                        });
                    }
                    self.sync_scroll(end_line);
                }
            }
            "markdown_preview" => {
                // Open README.md first so there is actual markdown to render,
                // then switch the active buffer to Preview mode so the rich
                // Markdown renderer (headings, tables, Mermaid) is shown
                // immediately on frame 1 instead of the Code tab.
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("README.md");
                self.open_file(path, cx);
                self.set_preview_mode(PreviewMode::Preview, cx);
                // `set_preview_mode` mutates `buf.preview_mode`; re-sync
                // `self.preview_state` so the render path (which keys on the
                // synced `PreviewState`) paints the styled Markdown Preview on
                // frame 1, not raw source code. No network fetch is involved —
                // all image refs in README.md are local SVG assets.
                self.sync_preview_state(cx);
            }
            "image_preview" => {
                // Open logo.svg — the image viewer renders it natively.
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("docs/screenshots/logo.svg");
                self.open_file(path, cx);
                if let Some(buf) = self.session.workspace.active_buffer_mut() {
                    buf.preview_mode = meow_core::buffer_kind::PreviewMode::Preview;
                }
            }
            "binary_preview" => {
                // Open a small binary fixture to test the binary hex inspector.
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("tests/fixtures/sample.bin");
                self.open_file(path, cx);
            }
            "luna_dock" => {
                self.qa_open_view_rs(cx);
                self.luna_ui.luna_open = true;
            }
            "find_replace" => {
                self.qa_open_view_rs(cx);
                self.find_replace_open = true;
                if let Some(buf) = self.session.workspace.active_buffer() {
                    self.find_replace.query = "pub".to_string();
                    self.find_replace.replacement = "pub(crate)".to_string();
                    self.find_replace.find_all(buf);
                }
            }
            "split_editor" => {
                self.qa_open_view_rs(cx);
                self.open_file(
                    std::path::PathBuf::from("crates/meow-core/src/buffer.rs"),
                    cx,
                );
                let current_idx = self.session.workspace.active_buffer;
                let buffer_count = self.session.workspace.buffers.len();
                self.split.toggle(current_idx, buffer_count);
                if self.split.enabled {
                    self.focus_secondary_pane();
                }
                cx.notify();
            }
            "problems_drawer" => {
                self.qa_open_view_rs(cx);
                self.runner.open = true;
                self.runner.tab = BottomDrawerTab::Problems;
                let active_path = self
                    .session
                    .workspace
                    .active_buffer()
                    .and_then(|b| b.path.clone())
                    .unwrap_or(std::path::PathBuf::from("crates/meow-ui/src/view.rs"));
                self.session.lsp_state.set_diagnostics(
                    active_path,
                    vec![
                        meow_engine::lsp_diagnostics::EngineDiagnostic {
                            line: 0,
                            start_col: 0,
                            end_col: 3,
                            severity: meow_engine::lsp_diagnostics::DiagnosticSeverity::Error,
                            message: "unused import: `foo`".to_string(),
                            source: Some("rustc".to_string()),
                        },
                        meow_engine::lsp_diagnostics::EngineDiagnostic {
                            line: 5,
                            start_col: 4,
                            end_col: 10,
                            severity: meow_engine::lsp_diagnostics::DiagnosticSeverity::Error,
                            message: "missing semicolon".to_string(),
                            source: Some("rustc".to_string()),
                        },
                        meow_engine::lsp_diagnostics::EngineDiagnostic {
                            line: 10,
                            start_col: 2,
                            end_col: 8,
                            severity: meow_engine::lsp_diagnostics::DiagnosticSeverity::Warning,
                            message: "variable never read".to_string(),
                            source: Some("rustc".to_string()),
                        },
                    ],
                );
                cx.notify();
            }
            "symbols_sheet" => {
                self.qa_open_view_rs(cx);
                self.symbol_picker.open = true;
                self.symbol_picker.query.clear();
                self.symbol_picker.selected = 0;
                self.symbol_picker.items = self
                    .get_buffer()
                    .map(|buf| {
                        let text: String = (0..buf.line_count())
                            .filter_map(|l| buf.line_str(l))
                            .collect::<Vec<_>>()
                            .join("\n");
                        meow_core::symbols::extract_symbols(&text, buf.language)
                    })
                    .unwrap_or_default();
                cx.notify();
            }
            "git_panel" => {
                self.qa_open_view_rs(cx);
                self.session.workspace.sidebar_open = false;
                self.session.workspace.outline_open = false;
                self.git_sidebar.open = true;
                self.focus_git_commit(cx);
                self.refresh_git_snapshot(cx);
                cx.notify();
            }
            "command_runner" => {
                self.session.workspace.home_screen = false;
                self.runner.open = true;
                self.runner.set_active_input(String::new());
                self.focus_command_runner(cx);
                cx.notify();
            }
            "keybindings_sheet" => {
                self.session.workspace.home_screen = false;
                self.keybindings_open = true;
                self.keybindings_filter.clear();
                self.keybindings_selected = 0;
                cx.notify();
            }
            "ws_symbols" => {
                self.qa_open_view_rs(cx);
                self.ws_symbol_picker.open = true;
                self.ws_symbol_picker.query.clear();
                self.ws_symbol_picker.selected = 0;
                let root = self.ws_symbol_root();
                self.ws_symbol_picker.items =
                    meow_engine::workspace_symbols::scan_workspace_symbols_default(&root);
                self.ws_symbol_picker.loading = false;
                cx.notify();
            }
            _ => {}
        }
        self.reconcile_focus_stack();
        cx.notify();
    }

    pub(crate) fn qa_open_view_rs(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.open_file(std::path::PathBuf::from("crates/meow-ui/src/view.rs"), cx);
    }
}
