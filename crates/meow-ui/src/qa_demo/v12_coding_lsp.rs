//! V12.0 Video 01: Real smart indentation (ZERO manual space spam!), auto-pairs,
//! LSP Completion / Hover / Diagnostics, and multi-language showcase.

use super::{sleep_ms, with_view};
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::{KeyInput, Position};
use meow_engine::completion_state::EngineCompletionItem;
use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
use meow_engine::lsp_state::CompletionKind;
use std::path::PathBuf;

/// `01_smart_coding_and_multilang_lsp.mp4` (~19s).
pub(super) async fn run_v12_01_coding_lsp(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    // 1. Open focus_stack.rs cleanly at end of `impl FocusStack` (line 178).
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.session.workspace.sidebar_open = true;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            let col = b.line_len(178).unwrap_or(0);
            b.set_cursor_position(Position { line: 178, col });
        }
        v.session.workspace.scroll_top = 166;
    }) {
        return;
    }
    sleep_ms(cx, 350).await;

    // Enter INSERT mode via real `A` -> real `Enter` x2 (zero manual spaces!).
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char('a'));
        v.session.handle_key(KeyInput::Enter);
        v.session.handle_key(KeyInput::Enter);
    });
    sleep_ms(cx, 220).await;

    // Type function header with auto-paired `()` and `{}` -> overtype `)` -> real `Enter`!
    let header = "pub fn overlays(&self) -> Vec<UiLayer> {";
    for ch in header.chars() {
        if !with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(ch));
            v.luna_ui.composer_blink_on = true;
        }) {
            return;
        }
        sleep_ms(cx, 34).await;
    }
    sleep_ms(cx, 180).await;
    // Real smart Enter splits `{|}` into 3 indented lines preserving base indent!
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Enter);
        if let Some(b) = v.session.workspace.active_buffer() {
            v.sync_scroll(b.cursor_position().line);
        }
    });
    sleep_ms(cx, 260).await;

    // Type body (starts right at auto-indented col 8!).
    for ch in "self.".chars() {
        with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(ch));
        });
        sleep_ms(cx, 48).await;
    }

    // Trigger LSP Completion popup right after `self.` and arrow down to `stack`.
    with_view(this, cx, |v, _| {
        let pos = v
            .session
            .workspace
            .active_buffer()
            .map(|b| b.cursor_position())
            .unwrap_or(Position { line: 181, col: 13 });
        let items = vec![
            EngineCompletionItem {
                label: "stack".into(),
                detail: Some("Vec<UiLayer>".into()),
                documentation: Some("Ordered focus stack with Editor anchored at 0.".into()),
                insert_text: Some("stack".into()),
                kind: CompletionKind::Field,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "top(&self)".into(),
                detail: Some("UiLayer".into()),
                documentation: Some("Top layer owning keyboard input.".into()),
                insert_text: Some("top()".into()),
                kind: CompletionKind::Method,
                is_snippet: false,
            },
            EngineCompletionItem {
                label: "layers(&self)".into(),
                detail: Some("&[UiLayer]".into()),
                documentation: None,
                insert_text: Some("layers()".into()),
                kind: CompletionKind::Method,
                is_snippet: false,
            },
        ];
        v.session
            .completion_state
            .completion
            .open(pos.line, pos.col, "".into(), items, false);
    });
    sleep_ms(cx, 550).await;
    with_view(this, cx, |v, _| {
        v.session.completion_state.completion.selected = 1;
    });
    sleep_ms(cx, 400).await;
    with_view(this, cx, |v, _| {
        v.session.completion_state.completion.selected = 0;
    });
    sleep_ms(cx, 300).await;
    // Accept completion `stack` and finish body.
    with_view(this, cx, |v, _| {
        v.session.completion_state.completion.dismiss();
        for ch in "stack.iter().copied().filter(|l| !l.is_peer_pane()).collect()".chars() {
            v.session.handle_key(KeyInput::Char(ch));
        }
    });
    sleep_ms(cx, 350).await;

    // LSP Diagnostics + Hover + Problems Drawer on view.rs.
    let vpath = PathBuf::from("crates/meow-ui/src/view.rs");
    with_view(this, cx, |v, c| {
        v.open_file(vpath.clone(), c);
        let mut diags = Vec::new();
        let mut add = |tok: &str, sev: DiagnosticSeverity, msg: &str| {
            let buf = v.session.workspace.active_buffer()?;
            for line in 0..buf.line_count() {
                if let Some(col) = buf.line_str(line).unwrap_or_default().find(tok) {
                    diags.push(EngineDiagnostic {
                        line,
                        start_col: col,
                        end_col: col + tok.len(),
                        severity: sev,
                        message: msg.into(),
                        source: Some("rust-analyzer".into()),
                    });
                    return Some((line, col));
                }
            }
            None
        };
        let err_pos = add(
            "activity_rail",
            DiagnosticSeverity::Error,
            "cannot find value `activity_rail`",
        );
        add("PreviewState", DiagnosticSeverity::Warning, "unused import");
        drop(add);
        if let Some((line, col)) = err_pos {
            if let Some(b) = v.session.workspace.active_buffer_mut() {
                b.set_cursor_position(Position { line, col });
            }
            v.session.lsp_state.show_hover(
                "pub mod activity_rail\n\nPrimary left-edge icon rail.".into(),
                vec!["error: cannot find value `activity_rail`".into()],
                line,
                col,
            );
        }
        v.session
            .lsp_state
            .set_active_server("rust".into(), "rust-analyzer".into());
        v.session.lsp_state.set_diagnostics(vpath, diags);
        v.runner.open = true;
        v.runner.tab = BottomDrawerTab::Problems;
    });
    sleep_ms(cx, 950).await;

    // 2. Multi-Language Showcase: Python (real colon + Enter auto-indent!), TS, Go, C, Rust.
    with_view(this, cx, |v, c| {
        v.session.lsp_state.dismiss_hover();
        v.runner.open = false;
        v.open_file(PathBuf::from("tests/fixtures/languages/test.py"), c);
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            let last = b.line_count().saturating_sub(1);
            let col = b.line_len(last).unwrap_or(0);
            b.set_cursor_position(Position { line: last, col });
        }
    });
    sleep_ms(cx, 350).await;
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char('a'));
        v.session.handle_key(KeyInput::Enter);
        v.session.handle_key(KeyInput::Enter);
    });
    for ch in "def greet(name):".chars() {
        with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(ch));
        });
        sleep_ms(cx, 42).await;
    }
    // Real Enter auto-indents line below by 4 spaces in Python!
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Enter);
    });
    sleep_ms(cx, 250).await;
    for ch in "return f\"hello {name}\"".chars() {
        with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(ch));
        });
        sleep_ms(cx, 34).await;
    }
    sleep_ms(cx, 450).await;

    // Rapid smooth tour through TypeScript, Go, C, and Rust fixtures.
    for (file, server) in [
        (
            "tests/fixtures/languages/test.ts",
            Some(("typescript", "tsserver")),
        ),
        ("tests/fixtures/languages/test.go", None),
        ("tests/fixtures/languages/test.c", Some(("c", "clangd"))),
        (
            "tests/fixtures/languages/test.rs",
            Some(("rust", "rust-analyzer")),
        ),
    ] {
        with_view(this, cx, |v, c| {
            v.session.handle_key(KeyInput::Esc);
            v.open_file(PathBuf::from(file), c);
            if let Some((lang, srv)) = server {
                v.session
                    .lsp_state
                    .set_active_server(lang.into(), srv.into());
            }
        });
        sleep_ms(cx, 650).await;
    }
}
