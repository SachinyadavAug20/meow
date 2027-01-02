//! Wave 17-20 QA actions for headless media capture.
//!
//! Kept in a separate file so `view_qa_media.rs` stays under the 300 LOC cap.
//! Same `impl EditorView`, so these methods are invoked from
//! `apply_qa_media_action` in `view_qa_media.rs`.

use crate::view::EditorView;
use gpui::Context;
use meow_core::Position;
use meow_engine::recent_projects::RecentProject;
use meow_engine::todo_scanner::{TodoItem, TodoTag};
use meow_lsp::types::{InlayHintKind, LspInlayHint, LspPosition, LspRange};
use std::path::PathBuf;

impl EditorView {
    /// Multi-Tab Command Runner + Performance HUD: open the runner drawer,
    /// add a second tab, seed ANSI-colored output with a clickable
    /// `file:line:col` link in the first tab, and switch the active tab so the
    /// tab strip shows 2+ tabs. Also enable the opt-in Performance HUD.
    pub(crate) fn qa_multi_tab_runner_hud(&mut self, cx: &mut Context<Self>) -> bool {
        self.session.workspace.home_screen = false;
        self.runner.open = true;
        self.runner.tab = crate::runner_state::BottomDrawerTab::Runner;
        // Add a second runner tab so the tab strip renders 2+ tabs.
        let _ = self.runner.add_tab();
        // Seed the first tab with ANSI-colored output and a clickable link.
        let first = self
            .runner
            .active_tab_mut()
            .expect("runner always has at least one tab");
        first.command = "cargo test --lib".to_string();
        first.output_lines = vec![
            "\u{1b}[32mtest result\u{1b}[0m: ok. \u{1b}[1m3\u{1b}[0m passed".to_string(),
            "\u{1b}[34mcrates/meow-ui/src/view/view_qa_media.rs:42\u{1b}[0m".to_string(),
            "   Compiling meow-ui v0.2.0".to_string(),
            "\u{1b}[33mwarning\u{1b}[0m: unused variable `x`".to_string(),
        ];
        first.exit_status = Some(0);
        first.elapsed_ms = 124;
        // Seed the second tab with a running command.
        if let Some(second) = self.runner.tabs.get_mut(1) {
            second.command = "cargo clippy --workspace".to_string();
            second.output_lines =
                vec!["\u{1b}[36mRunning\u{1b}[0m `cargo clippy --workspace`".to_string()];
            second.running = true;
        }
        // Enable the opt-in Performance HUD.
        self.perf_hud.enabled = true;
        cx.notify();
        true
    }

    /// Column ruler + LSP inlay hints: open a Rust file, pin the 100-column
    /// ruler, enable inlay hints, and seed a few hints so the muted inline
    /// chips render at end-of-line.
    pub(crate) fn qa_inlay_hints_rulers(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.rulers = vec![100];
        self.nav_ui.settings_inlay_hints = true;
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.nav_ui.inlay_hints.insert(
            path.clone(),
            vec![
                LspInlayHint {
                    range: LspRange::new(
                        LspPosition { line: 5, col: 12 },
                        LspPosition { line: 5, col: 12 },
                    ),
                    label: "&mut self".to_string(),
                    kind: Some(InlayHintKind::Parameter),
                    text_edits: Vec::new(),
                },
                LspInlayHint {
                    range: LspRange::new(
                        LspPosition { line: 8, col: 4 },
                        LspPosition { line: 8, col: 4 },
                    ),
                    label: "i32".to_string(),
                    kind: Some(InlayHintKind::Type),
                    text_edits: Vec::new(),
                },
            ],
        );
        // Make the active buffer's path match the seeded hints so they paint.
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.path = Some(path);
        }
        cx.notify();
        true
    }

    /// TODOs drawer tab + Recent Projects sheet: open the bottom drawer on the
    /// `TODOs` tab, seed a handful of TODO/FIXME/HACK/NOTE items, and open the
    /// `Ctrl+R` Recent Projects fuzzy sheet over it.
    pub(crate) fn qa_recent_projects_todos(&mut self, cx: &mut Context<Self>) -> bool {
        self.session.workspace.home_screen = false;
        self.runner.open = true;
        self.runner.tab = crate::runner_state::BottomDrawerTab::Todos;
        self.runner.todos = vec![
            TodoItem {
                tag: TodoTag::Todo,
                text: "Add per-language comment parsing".to_string(),
                rel_path: "crates/meow-engine/src/todo_scanner.rs".to_string(),
                line: 33,
            },
            TodoItem {
                tag: TodoTag::Fixme,
                text: "Handle CRLF line endings in scanner".to_string(),
                rel_path: "crates/meow-engine/src/todo_scanner.rs".to_string(),
                line: 71,
            },
            TodoItem {
                tag: TodoTag::Hack,
                text: "Work around tree-sitter node limit".to_string(),
                rel_path: "crates/meow-core/src/buffer.rs".to_string(),
                line: 12,
            },
            TodoItem {
                tag: TodoTag::Note,
                text: "Revisit after the 0.2.0 release".to_string(),
                rel_path: "crates/meow-ui/src/view/view_qa_media.rs".to_string(),
                line: 5,
            },
        ];
        self.runner.todos_scanned = true;
        // Open the Recent Projects sheet over the drawer.
        self.open_recent_projects_picker(cx);
        // Seed a couple of recents so the sheet isn't empty.
        let home = std::env::var("HOME").unwrap_or_default();
        self.recent_projects_picker.projects = vec![
            RecentProject {
                name: "meow".to_string(),
                path: PathBuf::from(home).join("Projects/meow"),
            },
            RecentProject {
                name: "demo-workspace".to_string(),
                path: PathBuf::from("/tmp/demo-workspace"),
            },
        ];
        cx.notify();
        true
    }

    /// Scratchpad pretty-printed JSON: open an untitled `Scratch-1` buffer,
    /// insert pretty-printed JSON, and land in Insert mode so the `SCRATCH`
    /// status-bar pill is visible.
    pub(crate) fn qa_scratchpad_json(&mut self, cx: &mut Context<Self>) -> bool {
        self.new_scratch(cx);
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.insert_str(
                Position::origin(),
                "{\n  \"name\": \"scratch\",\n  \"version\": 1,\n  \"items\": [\n    \"alpha\",\n    \"beta\"\n  ]\n}\n",
            );
            buf.dirty = false;
        }
        cx.notify();
        true
    }

    /// System & Workspace Health modal: open the sanitized
    /// `Help: System Health & Diagnostics` modal (no API keys or secrets).
    pub(crate) fn qa_system_health(&mut self, cx: &mut Context<Self>) -> bool {
        self.qa_open_view_rs(cx);
        self.health_open = true;
        cx.notify();
        true
    }
}
