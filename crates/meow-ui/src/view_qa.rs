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
        if self.apply_qa_lsp_action(&action, cx) {
            return;
        }
        // Zero-external-server Luna dock QA fixtures (defined in
        // `view_qa_luna.rs`).
        if self.apply_qa_luna_action(&action, cx) {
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
                // Open a source file so there's editor context, then open the
                // Luna AI dock so it can be visually verified.
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                self.open_file(path, cx);
                self.luna_ui.luna_open = true;
            }
            "find_replace" => {
                // Open a source file and open the Find & Replace overlay
                // (Ctrl+H) with matches highlighted (QA scenario 29_find_replace).
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                self.open_file(path, cx);
                self.find_replace_open = true;
                if let Some(buf) = self.session.workspace.active_buffer() {
                    // Seed a realistic query + replacement so the screenshot
                    // shows live highlighted matches and a non-zero counter.
                    self.find_replace.query = "pub".to_string();
                    self.find_replace.replacement = "pub(crate)".to_string();
                    self.find_replace.find_all(buf);
                }
            }
            "split_editor" => {
                // Open two files and enable vertical split (QA scenario 30).
                self.session.workspace.home_screen = false;
                let path1 = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                let path2 = std::path::PathBuf::from("crates/meow-core/src/buffer.rs");
                self.open_file(path1, cx);
                // Open second file in a new buffer.
                if let Some(buf) = self.session.workspace.active_buffer() {
                    let _ = buf;
                }
                self.open_file(path2, cx);
                let current_idx = self.session.workspace.active_buffer;
                let buffer_count = self.session.workspace.buffers.len();
                self.split.toggle(current_idx, buffer_count);
                cx.notify();
            }
            "problems_drawer" => {
                // Seed diagnostics and open the bottom drawer on Problems tab
                // (QA scenario 31).
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                self.open_file(path, cx);
                self.runner.open = true;
                self.runner.tab = BottomDrawerTab::Problems;
                // Seed realistic diagnostics via LSP state.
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
                // Open a source file and open Go-to-Symbol sheet (QA scenario 32).
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                self.open_file(path, cx);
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
                // Open the Source Control sidebar (QA scenario 33).
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                self.open_file(path, cx);
                self.git_sidebar.open = true;
                self.refresh_git_snapshot(cx);
                cx.notify();
            }
            "command_runner" => {
                // Open the bottom Command Runner drawer (QA scenario 34).
                self.session.workspace.home_screen = false;
                self.runner.open = true;
                self.runner.input = String::new();
                cx.notify();
            }
            "keybindings_sheet" => {
                // Open the F1 Keybindings Reference Sheet (QA scenario 35).
                self.session.workspace.home_screen = false;
                self.keybindings_open = true;
                self.keybindings_filter.clear();
                self.keybindings_selected = 0;
                cx.notify();
            }
            "ws_symbols" => {
                // Open the Ctrl+T Workspace Symbol Search sheet (QA scenario 36).
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("crates/meow-ui/src/view.rs");
                self.open_file(path, cx);
                self.ws_symbol_picker.open = true;
                self.ws_symbol_picker.query.clear();
                self.ws_symbol_picker.selected = 0;
                cx.notify();
            }
            _ => {}
        }
        cx.notify();
    }
}
