//! Live-motion demo scenes 1–3: Explorer & coding, fuzzy/theme switch,
//! and Split Editor + Find/Replace + LSP hover/diagnostics.

use super::{sleep_ms, with_view};
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::{KeyInput, Mode};
use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
use std::path::PathBuf;

/// Scene 1 (~10s): Launch → Explorer → open focus_stack.rs → Vim scroll →
/// INSERT mode typing Rust code with shifted symbols (`Vec<UiLayer>`, `=>`, `{}`)
/// → Esc back to NORMAL.
pub(super) async fn run_scene1_coding(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    let path = PathBuf::from("crates/meow-ui/src/focus_stack.rs");
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.session.workspace.sidebar_open = true;
        v.open_file(path, c);
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            b.set_cursor_position(meow_core::Position { line: 168, col: 0 });
        }
        v.session.workspace.scroll_top = 158;
    }) {
        return;
    }
    sleep_ms(cx, 650).await;

    // Smooth Vim navigation down to the closing brace of `impl FocusStack`.
    for _ in 0..10 {
        if !with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char('j'));
            let line = v
                .session
                .workspace
                .active_buffer()
                .map(|b| b.cursor_position().line)
                .unwrap_or(0);
            v.sync_scroll(line);
        }) {
            return;
        }
        sleep_ms(cx, 95).await;
    }

    // Open a clean line inside `impl FocusStack` and enter INSERT mode.
    if !with_view(this, cx, |v, _| {
        v.session.vim.mode = Mode::Insert;
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            let col = b.line_len(178).unwrap_or(0);
            b.insert_str(meow_core::Position { line: 178, col }, "\n\n    ");
            b.set_cursor_position(meow_core::Position { line: 180, col: 4 });
        }
        v.session.workspace.scroll_top = 166;
    }) {
        return;
    }
    sleep_ms(cx, 350).await;

    // Valid, idiomatic Rust method with shifted symbols (`Vec<UiLayer>`, `|layer|`, `{ }`, `!`, `->`).
    let snippet = concat!(
        "pub fn overlays(&self) -> Vec<UiLayer> {\n",
        "        self.stack.iter().copied().filter(|layer| !layer.is_peer_pane()).collect()\n",
        "    }",
    );
    for ch in snippet.chars() {
        if !with_view(this, cx, |v, _| {
            v.session.vim.mode = Mode::Insert;
            v.luna_ui.composer_blink_on = true;
            if let Some(b) = v.session.workspace.active_buffer_mut() {
                let pos = b.cursor_position();
                b.insert_char(pos, ch);
            }
            if let Some(b) = v.session.workspace.active_buffer() {
                v.sync_scroll(b.cursor_position().line);
            }
        }) {
            return;
        }
        let delay = if matches!(ch, '<' | '>' | '{' | '}' | '|' | '\n' | ' ') {
            68
        } else {
            42
        };
        sleep_ms(cx, delay).await;
    }

    // Hold showing the crisp solid 2px Insert beam caret, then Esc to Normal.
    sleep_ms(cx, 1200).await;
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Esc);
    });
    sleep_ms(cx, 650).await;
}

/// Scene 2 (~10s): Fuzzy Finder live filtering (`view.rs`) → Command Palette
/// (`theme`) → instant Dark ↔ Light ↔ Dark theme switch.
pub(super) async fn run_scene2_search_theme(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    let path = PathBuf::from("crates/meow-ui/src/view.rs");
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.session.workspace.sidebar_open = true;
        v.open_file(path, c);
    }) {
        return;
    }
    sleep_ms(cx, 450).await;

    // Open Fuzzy File Finder (Ctrl+P).
    if !with_view(this, cx, |v, _| {
        v.session.vim.mode = Mode::FilePicker;
        v.session.vim.command_buf.clear();
        v.session.vim.file_picker_selected = 0;
    }) {
        return;
    }
    sleep_ms(cx, 450).await;

    for ch in "view.rs".chars() {
        if !with_view(this, cx, |v, _| {
            v.session.vim.command_buf.push(ch);
            v.session.vim.file_picker_selected = 0;
        }) {
            return;
        }
        sleep_ms(cx, 120).await;
    }
    sleep_ms(cx, 450).await;
    for sel in [1usize, 2, 1, 0] {
        if !with_view(this, cx, |v, _| {
            v.session.vim.file_picker_selected = sel;
        }) {
            return;
        }
        sleep_ms(cx, 220).await;
    }

    // Close Fuzzy Finder, open Command Palette.
    if !with_view(this, cx, |v, c| {
        v.session.vim.mode = Mode::Normal;
        v.session.vim.command_buf.clear();
        v.palette_open(c);
    }) {
        return;
    }
    sleep_ms(cx, 450).await;

    for ch in "theme".chars() {
        if !with_view(this, cx, |v, c| {
            let mut f = v.palette_filter.clone();
            f.push(ch);
            v.palette_set_filter(f, c);
        }) {
            return;
        }
        sleep_ms(cx, 125).await;
    }
    sleep_ms(cx, 500).await;

    // Switch live Dark -> Light theme!
    if !with_view(this, cx, |v, c| {
        v.palette_close(c);
        v.theme_engine.switch("github-light");
        v.theme = v.theme_engine.current_theme().clone();
    }) {
        return;
    }
    sleep_ms(cx, 1200).await;

    // Smooth scroll in Light theme so light-mode polish is unmistakably live.
    for _ in 0..8 {
        if !with_view(this, cx, |v, _| {
            v.session.workspace.scroll_top = v.session.workspace.scroll_top.saturating_add(2);
        }) {
            return;
        }
        sleep_ms(cx, 140).await;
    }
    sleep_ms(cx, 500).await;

    // Switch cleanly back to Dark theme.
    with_view(this, cx, |v, _| {
        v.theme_engine.switch("meow-midnight");
        v.theme = v.theme_engine.current_theme().clone();
    });
    sleep_ms(cx, 800).await;
}

/// Scene 3 (~10s): Side-by-side Split Editor → smooth scroll → Find/Replace
/// typing `FocusStack` → LSP diagnostics squiggles + Problems drawer + Hover card.
pub(super) async fn run_scene3_split_lsp(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
        let idx = v.session.workspace.active_buffer;
        let count = v.session.workspace.buffers.len();
        v.split.toggle(idx, count);
        if v.split.enabled {
            v.focus_secondary_pane();
        }
    }) {
        return;
    }
    sleep_ms(cx, 650).await;

    // Scroll secondary pane smoothly.
    for _ in 0..10 {
        if !with_view(this, cx, |v, _| {
            v.split.secondary_scroll_row = v.split.secondary_scroll_row.saturating_add(2);
        }) {
            return;
        }
        sleep_ms(cx, 110).await;
    }

    // Open Find & Replace and type `FocusStack` character-by-character.
    if !with_view(this, cx, |v, c| {
        v.find_replace_open = true;
        v.find_replace_focus = false;
        v.find_replace.query.clear();
        v.find_replace.replacement.clear();
        v.reset_composer_blink(c);
    }) {
        return;
    }
    for ch in "FocusStack".chars() {
        if !with_view(this, cx, |v, _| {
            v.find_replace.query.push(ch);
            v.luna_ui.composer_blink_on = true;
            if let Some(buf) = v.session.workspace.active_buffer() {
                v.find_replace.find_all(buf);
            }
        }) {
            return;
        }
        sleep_ms(cx, 95).await;
    }
    sleep_ms(cx, 650).await;

    // Close Find, open Problems drawer + seed LSP diagnostics + Hover card.
    if !with_view(this, cx, |v, _| {
        v.find_replace_open = false;
        v.split.enabled = false;
        v.focus_editor_pane();
        v.runner.open = true;
        v.runner.tab = BottomDrawerTab::Problems;
        let p = PathBuf::from("crates/meow-ui/src/view.rs");
        v.session
            .lsp_state
            .set_active_server("rust".to_string(), "rust-analyzer".to_string());
        v.session.lsp_state.set_diagnostics(
            p,
            vec![
                EngineDiagnostic {
                    line: 6,
                    start_col: 4,
                    end_col: 17,
                    severity: DiagnosticSeverity::Error,
                    message: "cannot find value `activity_rail` in this scope".into(),
                    source: Some("rustc".into()),
                },
                EngineDiagnostic {
                    line: 11,
                    start_col: 8,
                    end_col: 20,
                    severity: DiagnosticSeverity::Warning,
                    message: "unused import: `PreviewState`".into(),
                    source: Some("rustc".into()),
                },
            ],
        );
    }) {
        return;
    }
    sleep_ms(cx, 900).await;

    with_view(this, cx, |v, _| {
        v.session.lsp_state.show_hover(
            "pub struct FocusStack\n\nSingle source of truth for keyboard focus ownership, active 2px accent bar, hollow vs solid cursor, and LIFO Esc dismissal.".into(),
            vec!["error: cannot find value `activity_rail` in this scope".into()],
            5,
            4,
        );
    });
    sleep_ms(cx, 1800).await;
}
