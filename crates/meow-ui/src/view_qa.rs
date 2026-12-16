use crate::view::EditorView;
use gpui::Context;
use meow_core::Mode;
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
                // Open README.md and switch to Preview mode.
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("README.md");
                self.open_file(path, cx);
                if let Some(buf) = self.session.workspace.active_buffer_mut() {
                    buf.preview_mode = meow_core::buffer_kind::PreviewMode::Preview;
                }
            }
            "image_preview" => {
                // Open logo.svg — the image viewer renders it natively.
                self.session.workspace.home_screen = false;
                let path = std::path::PathBuf::from("docs/screenshots/logo.svg");
                self.open_file(path, cx);
            }
            "binary_preview" => {
                // Open a binary fixture as a binary inspector.
                self.session.workspace.home_screen = false;
                let debug_path = std::path::PathBuf::from("target/debug/meow");
                let release_path = std::path::PathBuf::from("target/release/meow");
                let path = if debug_path.is_file() {
                    debug_path
                } else if release_path.is_file() {
                    release_path
                } else {
                    // Fall back to any binary file in the repo.
                    std::path::PathBuf::from("Cargo.lock")
                };
                self.open_file(path, cx);
            }
            _ => {}
        }
        cx.notify();
    }
}
