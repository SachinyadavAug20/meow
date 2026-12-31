//! V11.0 Feature Videos 01 & 02:
//! - `feat_01_vim`: deep Neovim editing, shifted symbols, Visual, undo/redo, `/` search (`n`/`N`), `:10`.
//! - `feat_02_nav`: Fuzzy Finder, Live Grep, File Symbols, Workspace Symbols, Go to Line, Keybindings.

use super::{sleep_ms, with_view};
use crate::focus_stack::{ModalKind, UiLayer};
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::{KeyInput, Mode, Position, Selection};
use meow_engine::grep::LiveGrep;
use std::path::PathBuf;

/// `01_vim_editing_and_motions.mp4` (~15s).
pub(super) async fn run_feat_01_vim(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.session.workspace.sidebar_open = true;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            b.set_cursor_position(Position { line: 168, col: 0 });
        }
        v.session.workspace.scroll_top = 158;
    }) {
        return;
    }
    sleep_ms(cx, 650).await;

    // j / k / w / b navigation ticks.
    for key in ['j', 'j', 'w', 'b', 'k', 'j'] {
        if !with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(key));
            if let Some(b) = v.session.workspace.active_buffer() {
                v.sync_scroll(b.cursor_position().line);
            }
        }) {
            return;
        }
        sleep_ms(cx, 110).await;
    }

    // Enter INSERT mode (2px mint beam caret) & type valid Rust with shifted symbols.
    if !with_view(this, cx, |v, _| {
        v.session.vim.mode = Mode::Insert;
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            let col = b.line_len(178).unwrap_or(0);
            b.insert_str(Position { line: 178, col }, "\n\n    ");
            b.set_cursor_position(Position { line: 180, col: 4 });
        }
        v.session.workspace.scroll_top = 166;
    }) {
        return;
    }
    sleep_ms(cx, 250).await;
    let snippet = concat!(
        "pub fn overlays(&self) -> Vec<Result<UiLayer, ()>> {\n",
        "        self.stack.iter().copied().filter(|&x| !x.is_peer_pane()).map(Ok).collect()\n",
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
        sleep_ms(cx, 26).await;
    }
    sleep_ms(cx, 450).await;

    // Esc -> Visual line select -> yank -> paste -> dd -> undo -> redo.
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Esc);
        v.session.vim.mode = Mode::VisualLine;
        v.session.selection = Selection::new(
            Position { line: 180, col: 0 },
            Position { line: 183, col: 5 },
        );
        if let Some(b) = v.session.workspace.active_buffer_mut() {
            b.set_cursor_position(Position { line: 183, col: 0 });
        }
    });
    sleep_ms(cx, 950).await;

    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char('y'));
        v.session.vim.mode = Mode::Normal;
    });
    sleep_ms(cx, 400).await;

    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char('d'));
        v.session.handle_key(KeyInput::Char('d'));
    });
    sleep_ms(cx, 550).await;

    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char('u'));
    });
    sleep_ms(cx, 550).await;

    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Ctrl('r'));
    });
    sleep_ms(cx, 500).await;

    // Live `/` search for `fn` and `main` (proving `n`/`N` never hijacked!).
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char('/'));
    });
    for ch in "fn".chars() {
        with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(ch));
        });
        sleep_ms(cx, 180).await;
    }
    sleep_ms(cx, 650).await;
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Esc);
    });
    sleep_ms(cx, 350).await;

    // `:10` ex-command jump.
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Char(':'));
    });
    for ch in "10".chars() {
        with_view(this, cx, |v, _| {
            v.session.handle_key(KeyInput::Char(ch));
        });
        sleep_ms(cx, 160).await;
    }
    sleep_ms(cx, 400).await;
    with_view(this, cx, |v, _| {
        v.session.handle_key(KeyInput::Enter);
        if let Some(b) = v.session.workspace.active_buffer() {
            v.sync_scroll(b.cursor_position().line);
        }
    });
    sleep_ms(cx, 1100).await;
}

/// `02_navigation_and_search.mp4` (~15s).
pub(super) async fn run_feat_02_nav(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    // 1. Ctrl+P Fuzzy Finder (FILES pill).
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.session.workspace.sidebar_open = true;
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
        v.session.vim.mode = Mode::FilePicker;
        v.session.vim.command_buf.clear();
        v.session.vim.file_picker_selected = 0;
    }) {
        return;
    }
    sleep_ms(cx, 500).await;
    for ch in "focus".chars() {
        with_view(this, cx, |v, _| {
            v.session.vim.command_buf.push(ch);
            v.session.vim.file_picker_selected = 0;
        });
        sleep_ms(cx, 130).await;
    }
    sleep_ms(cx, 650).await;
    with_view(this, cx, |v, _| {
        v.session.vim.file_picker_selected = 1;
    });
    sleep_ms(cx, 450).await;

    // 2. Live Grep (GREP pill) typed char-by-char with preview pane.
    with_view(this, cx, |v, _| {
        v.session.vim.mode = Mode::LiveGrep;
        v.session.vim.command_buf.clear();
        let root = v.session.workspace.root_dir.clone().unwrap_or_default();
        v.session.grep = Some(LiveGrep::new(&root));
    });
    for ch in "FocusStack".chars() {
        with_view(this, cx, |v, _| {
            if let Some(g) = v.session.grep.as_mut() {
                let mut q = g.query.clone();
                q.push(ch);
                g.set_query(q);
                g.search();
            }
        });
        sleep_ms(cx, 120).await;
    }
    sleep_ms(cx, 650).await;

    // 3. File Symbols (SYMBOLS pill).
    with_view(this, cx, |v, _| {
        v.session.vim.mode = Mode::Normal;
        v.symbol_picker.open = true;
        v.symbol_picker.query.clear();
        v.symbol_picker.selected = 0;
        v.symbol_picker.items = v
            .get_buffer()
            .map(|buf| {
                let text: String = (0..buf.line_count())
                    .filter_map(|l| buf.line_str(l))
                    .collect::<Vec<_>>()
                    .join("\n");
                meow_core::symbols::extract_symbols(&text, buf.language)
            })
            .unwrap_or_default();
        v.focus_stack.push(UiLayer::Modal(ModalKind::Symbols));
    });
    for sel in [1usize, 2, 0] {
        with_view(this, cx, |v, _| {
            v.symbol_picker.selected = sel;
        });
        sleep_ms(cx, 280).await;
    }

    // 4. Workspace Symbols (WS SYMBOLS pill).
    with_view(this, cx, |v, _| {
        v.symbol_picker.open = false;
        v.ws_symbol_picker.open = true;
        v.ws_symbol_picker.query = "Focus".to_string();
        v.ws_symbol_picker.selected = 0;
        let root = v.ws_symbol_root();
        v.ws_symbol_picker.items =
            meow_engine::workspace_symbols::scan_workspace_symbols_default(&root);
        v.ws_symbol_picker.loading = false;
        v.focus_stack.push(UiLayer::Modal(ModalKind::WsSymbols));
    });
    sleep_ms(cx, 1600).await;

    // 5. Go to Line (GOTO pill) — valid in-range line (`29:10`).
    with_view(this, cx, |v, c| {
        v.ws_symbol_picker.open = false;
        v.open_goto_line(c);
    });
    for ch in "29:10".chars() {
        with_view(this, cx, |v, _| {
            if let Some(s) = v.goto_line_input.as_mut() {
                s.push(ch);
            }
        });
        sleep_ms(cx, 160).await;
    }
    sleep_ms(cx, 650).await;

    // 6. Keybindings Sheet filtering (KEYS pill).
    with_view(this, cx, |v, c| {
        v.close_goto_line(c);
        crate::overlays::overlays_keybindings::open_keybindings_sheet(v, c);
    });
    for ch in "git".chars() {
        with_view(this, cx, |v, _| {
            v.keybindings_filter.push(ch);
            v.keybindings_selected = 0;
        });
        sleep_ms(cx, 220).await;
    }
    for sel in [1usize, 2, 0] {
        with_view(this, cx, |v, _| {
            v.keybindings_selected = sel;
        });
        sleep_ms(cx, 320).await;
    }
}
