//! Wave 17-20 demo scene:
//! `feat_07_responsive_pro_tools`: Multi-Tab Command Runner + Performance HUD,
//! Ctrl+R Recent Projects + TODOs drawer, Ctrl+Alt+N Scratchpad + Pretty JSON,
//! and the Help: System Health & Diagnostics modal.

use super::{sleep_ms, with_view};
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::Position;
use meow_engine::recent_projects::RecentProject;
use meow_engine::todo_scanner::{TodoItem, TodoTag};
use std::path::PathBuf;

/// `v020_06_responsive_and_pro_tools.mp4` (~14s).
pub(super) async fn run_feat_07_responsive_pro_tools(
    this: &WeakEntity<EditorView>,
    cx: &mut AsyncApp,
) {
    // Segment 1: Multi-Tab Command Runner + Performance HUD (~4s).
    if !with_view(this, cx, |v, _| {
        v.session.workspace.home_screen = false;
        v.runner.open = true;
        v.runner.tab = BottomDrawerTab::Runner;
        let _ = v.runner.add_tab();
        if let Some(first) = v.runner.active_tab_mut() {
            first.command = "cargo test --lib".to_string();
            first.output_lines = vec![
                "\u{1b}[32mtest result\u{1b}[0m: ok. 3 passed".to_string(),
                "\u{1b}[34mcrates/meow-ui/src/view.rs:42\u{1b}[0m".to_string(),
            ];
            first.exit_status = Some(0);
        }
        if let Some(second) = v.runner.tabs.get_mut(1) {
            second.command = "cargo clippy --workspace".to_string();
            second.output_lines = vec!["\u{1b}[36mRunning\u{1b}[0m `cargo clippy`".to_string()];
            second.running = true;
        }
        v.perf_hud.enabled = true;
    }) {
        return;
    }
    sleep_ms(cx, 1200).await;

    // Segment 2: Ctrl+R Recent Projects fuzzy sheet (~3s).
    if !with_view(this, cx, |v, c| {
        v.runner.open = false;
        let home = std::env::var("HOME").unwrap_or_default();
        v.recent_projects_picker.projects = vec![
            RecentProject {
                name: "meow".to_string(),
                path: PathBuf::from(home).join("Projects/meow"),
            },
            RecentProject {
                name: "demo-workspace".to_string(),
                path: PathBuf::from("/tmp/demo-workspace"),
            },
        ];
        v.open_recent_projects_picker(c);
    }) {
        return;
    }
    sleep_ms(cx, 1000).await;

    // Segment 3: TODOs drawer tab (~3s).
    if !with_view(this, cx, |v, _| {
        v.recent_projects_picker.open = false;
        v.runner.open = true;
        v.runner.tab = BottomDrawerTab::Todos;
        v.runner.todos = vec![
            TodoItem {
                tag: TodoTag::Fixme,
                text: "Handle CRLF line endings in scanner".to_string(),
                rel_path: "crates/meow-engine/src/todo_scanner.rs".to_string(),
                line: 71,
            },
            TodoItem {
                tag: TodoTag::Todo,
                text: "Add per-language comment parsing".to_string(),
                rel_path: "crates/meow-engine/src/todo_scanner.rs".to_string(),
                line: 33,
            },
        ];
        v.runner.todos_scanned = true;
    }) {
        return;
    }
    sleep_ms(cx, 1000).await;

    // Segment 4: Ctrl+Alt+N Scratchpad + pretty-printed JSON (~3s).
    if !with_view(this, cx, |v, c| {
        v.runner.open = false;
        v.new_scratch(c);
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            b.insert_str(
                Position::origin(),
                "{\n  \"name\": \"scratch\",\n  \"version\": 1,\n  \"items\": [\n    \"alpha\",\n    \"beta\"\n  ]\n}\n",
            );
            b.dirty = false;
        }
    }) {
        return;
    }
    sleep_ms(cx, 1000).await;

    // Segment 5: Help: System Health & Diagnostics modal (~3s).
    if !with_view(this, cx, |v, _| {
        v.health_open = true;
    }) {
        return;
    }
    sleep_ms(cx, 1200).await;
}
