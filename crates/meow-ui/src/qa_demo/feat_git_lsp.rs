//! V11.0 Feature Videos 03 & 04:
//! - `feat_03_git_runner`: Source Control commit box + gutter + Command Runner + tabs.
//! - `feat_04_lsp`: Diagnostics squiggles, gutter icons, Hover card, F2 Rename, Problems drawer.

use super::{sleep_ms, with_view};
use crate::focus_stack::{DialogKind, UiLayer};
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::Position;
use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
use std::path::PathBuf;

/// `03_git_and_command_runner.mp4` (~14s).
pub(super) async fn run_feat_03_git_runner(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    // 1. Source Control sidebar open with GIT pill + 2px caret.
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
        v.git_sidebar.open = true;
        v.focus_git_commit(c);
        v.refresh_git_snapshot(c);
    }) {
        return;
    }
    sleep_ms(cx, 1000).await;

    // Type a realistic commit message character-by-character.
    for ch in "fix(ui): unify 2px blinking carets".chars() {
        with_view(this, cx, |v, _| {
            v.git_sidebar.commit_input.push(ch);
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, 60).await;
    }
    sleep_ms(cx, 1000).await;

    // Scroll changed files briefly.
    for _ in 0..4 {
        with_view(this, cx, |v, _| {
            v.git_sidebar.scroll.scroll_to_item(2);
        });
        sleep_ms(cx, 250).await;
    }

    // 2. Open Command Runner drawer (RUNNER pill + 2px caret).
    with_view(this, cx, |v, c| {
        v.runner.open = true;
        v.runner.set_active_input(String::new());
        if let Some(tab) = v.runner.active_tab_mut() {
            tab.output_lines.clear();
        }
        v.focus_command_runner(c);
    });
    sleep_ms(cx, 600).await;

    let cmd = "echo \"meow runner ready\"";
    for ch in cmd.chars() {
        with_view(this, cx, |v, _| {
            let mut s = v.runner.active_input();
            s.push(ch);
            v.runner.set_active_input(s);
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, 60).await;
    }
    sleep_ms(cx, 500).await;

    // Execute the safe command and show live output.
    with_view(this, cx, |v, c| {
        crate::runner_commands::run_command(v, cmd.to_string(), c);
    });
    sleep_ms(cx, 1700).await;

    // Switch across Problems and TODOs tabs cleanly.
    with_view(this, cx, |v, _| {
        v.runner.focused_input = false;
        v.runner.tab = BottomDrawerTab::Problems;
        v.focus_stack.focus_pane(UiLayer::ProblemsDrawer);
    });
    sleep_ms(cx, 1200).await;

    with_view(this, cx, |v, _| {
        v.runner.tab = BottomDrawerTab::Todos;
    });
    sleep_ms(cx, 1400).await;
}

/// `04_lsp_and_diagnostics.mp4` (~10.5s).
pub(super) async fn run_feat_04_lsp(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    let path = PathBuf::from("crates/meow-ui/src/view.rs");
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(path.clone(), c);
        let mut diags = Vec::new();
        let mut add = |token: &str, severity: DiagnosticSeverity, msg: &str| {
            let buf = v.session.workspace.active_buffer()?;
            for line in 0..buf.line_count() {
                let text = buf.line_str(line).unwrap_or_default();
                if let Some(col) = text.find(token) {
                    diags.push(EngineDiagnostic {
                        line,
                        start_col: col,
                        end_col: col + token.len(),
                        severity,
                        message: msg.into(),
                        source: Some("rustc".into()),
                    });
                    return Some((line, col));
                }
            }
            None
        };
        let err_pos = add(
            "activity_rail",
            DiagnosticSeverity::Error,
            "cannot find value `activity_rail` in this scope",
        );
        add(
            "PreviewState",
            DiagnosticSeverity::Warning,
            "unused import: `PreviewState`",
        );
        if let Some((line, col)) = err_pos
            && let Some(b) = v.session.workspace.active_buffer_mut()
        {
            b.set_cursor_position(Position { line, col });
        }
        v.session
            .lsp_state
            .set_active_server("rust".into(), "rust-analyzer".into());
        v.session.lsp_state.set_diagnostics(path, diags);
    }) {
        return;
    }
    sleep_ms(cx, 700).await;

    // Move cursor across diagnostic lines smoothly.
    for _ in 0..5 {
        with_view(this, cx, |v, _| {
            v.session.handle_key(meow_core::KeyInput::Char('j'));
        });
        sleep_ms(cx, 220).await;
    }
    for _ in 0..5 {
        with_view(this, cx, |v, _| {
            v.session.handle_key(meow_core::KeyInput::Char('k'));
        });
        sleep_ms(cx, 220).await;
    }

    // Show LSP Hover card cleanly anchored below the error token.
    with_view(this, cx, |v, _| {
        let pos = v
            .session
            .workspace
            .active_buffer()
            .map(|b| b.cursor_position())
            .unwrap_or(Position { line: 7, col: 8 });
        v.session.lsp_state.show_hover(
            "pub mod activity_rail\n\nPrimary icon rail on the far left edge of the editor shell."
                .into(),
            vec!["error: cannot find value `activity_rail` in this scope".into()],
            pos.line,
            pos.col,
        );
    });
    sleep_ms(cx, 1200).await;

    // Dismiss hover, trigger F2 LSP Rename prompt (RENAME pill + 2px caret).
    with_view(this, cx, |v, c| {
        v.session.lsp_state.dismiss_hover();
        v.session.completion_state.rename.visible = true;
        v.session.completion_state.rename.line = 10;
        v.session.completion_state.rename.col = 8;
        v.session.completion_state.rename.input = "minimap_cache".into();
        v.focus_stack.push(UiLayer::Dialog(DialogKind::LspRename));
        v.reset_composer_blink(c);
    });
    for ch in "_v2_final".chars() {
        with_view(this, cx, |v, _| {
            v.session.completion_state.rename.input.push(ch);
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, 190).await;
    }
    sleep_ms(cx, 850).await;

    // Dismiss rename and open Problems Drawer (PROBLEMS pill, Fix with Luna).
    with_view(this, cx, |v, _| {
        v.session.completion_state.rename.dismiss();
        v.focus_stack.remove(UiLayer::Dialog(DialogKind::LspRename));
        v.runner.open = true;
        v.runner.tab = BottomDrawerTab::Problems;
        v.focus_stack.focus_pane(UiLayer::ProblemsDrawer);
    });
    sleep_ms(cx, 900).await;
    // Scroll editor slightly behind the open Problems drawer to show live motion.
    for _ in 0..8 {
        with_view(this, cx, |v, _| {
            v.session.workspace.scroll_top = v.session.workspace.scroll_top.saturating_add(1);
        });
        sleep_ms(cx, 180).await;
    }
}
