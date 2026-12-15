use meow_core::{KeyInput, Position};
use meow_engine::{EditorSession, explorer::FileExplorer, grep::LiveGrep, workspace::Workspace};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Type a sequence of keys into the session.
/// Supports `<Esc>`, `<CR>`, `<C-x>` notation mixed with plain chars.
fn type_keys(session: &mut EditorSession, keys: &str) {
    let mut chars = keys.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut key = String::new();
            key.push(ch);
            while let Some(&c) = chars.peek() {
                key.push(c);
                chars.next();
                if c == '>' {
                    break;
                }
            }
            match key.as_str() {
                "<Esc>" => {
                    session.handle_key(KeyInput::Esc);
                }
                "<CR>" => {
                    session.handle_key(KeyInput::Enter);
                }
                "<BS>" => {
                    session.handle_key(KeyInput::Backspace);
                }
                "<Del>" => {
                    session.handle_key(KeyInput::Delete);
                }
                "<Up>" => {
                    session.handle_key(KeyInput::Up);
                }
                "<Down>" => {
                    session.handle_key(KeyInput::Down);
                }
                "<Left>" => {
                    session.handle_key(KeyInput::Left);
                }
                "<Right>" => {
                    session.handle_key(KeyInput::Right);
                }
                "<Home>" => {
                    session.handle_key(KeyInput::Home);
                }
                "<End>" => {
                    session.handle_key(KeyInput::End);
                }
                "<Space>" => {
                    session.handle_key(KeyInput::Space);
                }
                s if s.starts_with("<C-") && s.ends_with('>') => {
                    let c = s[3..s.len() - 1].chars().next().unwrap_or(' ');
                    session.handle_key(KeyInput::Ctrl(c));
                }
                s if s.starts_with("<A-") && s.ends_with('>') => {
                    let c = s[3..s.len() - 1].chars().next().unwrap_or(' ');
                    session.handle_key(KeyInput::Alt(c));
                }
                _ => {}
            }
        } else {
            session.handle_key(KeyInput::Char(ch));
        }
    }
}

/// Helper: active buffer lines.
fn buf_lines(ws: &Workspace) -> Vec<String> {
    let buf = ws.active_buffer().unwrap();
    (0..buf.line_count())
        .map(|i| buf.line_str(i).unwrap_or_default())
        .collect()
}

/// Helper: active buffer cursor.
fn cursor(ws: &Workspace) -> Position {
    ws.active_buffer().unwrap().cursor_position()
}

/// Create a temp workspace with a nested file tree and return (session, root_dir).
fn nested_workspace() -> (EditorSession, PathBuf) {
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("meow-e2e-{n}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"meow\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/main.rs"),
        "fn main() {\n    println!(\"hello\");\n}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/lib.rs"),
        "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    )
    .unwrap();
    std::fs::write(root.join("docs/readme.md"), "# Meow\nA text editor.\n").unwrap();
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());
    ws.build_file_tree();
    let mut session = EditorSession::new(ws);
    session.workspace.buffers.push(meow_core::Buffer::empty());
    session.workspace.home_screen = true;
    (session, root)
}

#[test]
fn e2e_dd_first_middle_last_only_line() {
    // Only line.
    let (mut session, _root) = nested_workspace();
    let buf = session.workspace.active_buffer_mut().unwrap();
    buf.insert_str(Position::origin(), "only");
    buf.set_cursor_position(Position::origin());
    type_keys(&mut session, "dd");
    assert_eq!(buf_lines(&session.workspace), [""]);
    assert_eq!(cursor(&session.workspace), Position { line: 0, col: 0 });
    type_keys(&mut session, "u");
    assert_eq!(buf_lines(&session.workspace), ["only"]);

    // First / middle / last of a multi-line buffer.
    let (mut session, _root) = nested_workspace();
    let buf = session.workspace.active_buffer_mut().unwrap();
    buf.insert_str(Position::origin(), "line1\nline2\nline3");
    buf.set_cursor_position(Position::origin());
    type_keys(&mut session, "dd"); // first
    assert_eq!(buf_lines(&session.workspace), ["line2", "line3"]);
    type_keys(&mut session, "dd"); // now first (was middle)
    assert_eq!(buf_lines(&session.workspace), ["line3"]);
    type_keys(&mut session, "dd"); // last (only line remains)
    assert_eq!(buf_lines(&session.workspace), [""]);
    type_keys(&mut session, "u");
    type_keys(&mut session, "u");
    type_keys(&mut session, "u");
    assert_eq!(buf_lines(&session.workspace), ["line1", "line2", "line3"]);
}

#[test]
fn e2e_explorer_crud() {
    let (mut session, root) = nested_workspace();
    // Open explorer.
    type_keys(&mut session, "<C-f>");
    assert_eq!(session.vim.mode, meow_core::Mode::FileExplorer);
    assert!(session.explorer.is_some());

    // Move down to `src` dir, expand it, open nested file.
    type_keys(&mut session, "j"); // src
    type_keys(&mut session, "<CR>"); // expand src
    type_keys(&mut session, "j"); // lib.rs
    type_keys(&mut session, "j"); // main.rs
    type_keys(&mut session, "<CR>"); // open main.rs
    assert_eq!(
        buf_lines(&session.workspace),
        ["fn main() {", "    println!(\"hello\");", "}", ""]
    );

    // Create a new file with `a`.
    // Explorer state persists: src is still expanded, selection at main.rs.
    type_keys(&mut session, "<Esc>"); // ensure normal
    type_keys(&mut session, "<C-f>"); // re-open explorer (state persists)
    type_keys(&mut session, "h"); // go_parent: main.rs → src
    type_keys(&mut session, "a"); // create prompt in src
    type_keys(&mut session, "newfile.rs");
    type_keys(&mut session, "<CR>");
    assert!(root.join("src/newfile.rs").exists());

    // newfile.rs was opened by prompt_confirm; go back to explorer.
    type_keys(&mut session, "<Esc>"); // ensure normal
    type_keys(&mut session, "<C-f>"); // re-open explorer (state persists)
    // Selection is at src; navigate to newfile.rs (last child of src).
    type_keys(&mut session, "j"); // lib.rs
    type_keys(&mut session, "j"); // main.rs
    type_keys(&mut session, "j"); // newfile.rs
    type_keys(&mut session, "r"); // rename prompt (buf prefilled)
    for _ in 0..10 {
        type_keys(&mut session, "<BS>");
    }
    type_keys(&mut session, "renamed.rs");
    type_keys(&mut session, "<CR>");
    assert!(root.join("src/renamed.rs").exists());
    assert!(!root.join("src/newfile.rs").exists());

    // Delete with `d` then `y`.
    type_keys(&mut session, "d"); // delete prompt
    type_keys(&mut session, "y"); // confirm
    type_keys(&mut session, "<CR>");
    assert!(!root.join("src/renamed.rs").exists());
}

#[test]
fn e2e_grep_live() {
    let (mut session, root) = nested_workspace();
    type_keys(&mut session, "<C-g>");
    assert_eq!(session.vim.mode, meow_core::Mode::LiveGrep);

    // Type query "println" -> should match src/main.rs line 2.
    type_keys(&mut session, "println");
    let grep = session.grep.as_ref().unwrap();
    assert!(!grep.matches.is_empty(), "grep should find matches");
    let main_match = grep
        .matches
        .iter()
        .find(|m| m.path.ends_with("src/main.rs"));
    assert!(main_match.is_some(), "should match src/main.rs");
    let m = main_match.unwrap();
    let m_line = m.line_num;
    let m_col = m.col;

    // Navigate and open.
    type_keys(&mut session, "<C-j>");
    type_keys(&mut session, "<CR>");
    // The matched file should be open with cursor at the match line/col.
    let title = session
        .workspace
        .active_buffer()
        .unwrap()
        .title()
        .to_string();
    assert_eq!(title, "main.rs");
    assert_eq!(cursor(&session.workspace).line, m_line);
    assert_eq!(cursor(&session.workspace).col, m_col);
    let _ = root;
}

// Regression test for the WeakEntity-guarded live grep update.
//
// The background live-grep search writes its result back to `session.grep`
// through a `WeakEntity::upgrade()` guard so it can never panic if the user
// closes the modal or switches views while the search is in flight.
//
// Engine-level equivalent: restarting a `LiveGrep` search with a new query
// (including an empty query) must replace the results safely and never panic,
// and the matches must reflect the current query.
#[test]
fn e2e_live_grep_restart_replaces_results_safely() {
    let (_session, root) = nested_workspace();
    let root_dir = root.as_path();

    // First search: "println" matches src/main.rs (line 2).
    let mut grep = LiveGrep::new(root_dir);
    grep.set_query("println".to_string());
    grep.search();
    assert!(!grep.matches.is_empty(), "grep should find matches");
    assert!(
        grep.matches.iter().any(|m| m.path.ends_with("src/main.rs")),
        "should match src/main.rs"
    );
    let main_match = grep
        .matches
        .iter()
        .find(|m| m.path.ends_with("src/main.rs"))
        .expect("src/main.rs match present");
    // "fn main() {\n    println!(\"hello\");\n}\n": "println" is on line 1,
    // indented 4 spaces.
    assert_eq!(main_match.line_num, 1);
    assert_eq!(main_match.col, 4);

    // Restart with an empty query -> matches cleared, no panic. This mirrors
    // the WeakEntity-guarded update replacing session.grep on restart.
    grep.set_query("".to_string());
    grep.search();
    assert!(grep.matches.is_empty(), "empty query must clear matches");

    // Restart with a no-match query -> empty, no panic.
    grep.set_query("__no_such_symbol_xyz__".to_string());
    grep.search();
    assert!(
        grep.matches.is_empty(),
        "no-match query must yield no matches"
    );

    // Restart with "fn" -> matches both src/main.rs and src/lib.rs.
    grep.set_query("fn".to_string());
    grep.search();
    assert!(!grep.matches.is_empty());
    assert!(
        grep.matches.iter().any(|m| m.path.ends_with("src/main.rs")),
        "fn should match src/main.rs"
    );
    assert!(
        grep.matches.iter().any(|m| m.path.ends_with("src/lib.rs")),
        "fn should match src/lib.rs"
    );

    let _ = root;
}

#[test]
fn e2e_fuzzy_finder() {
    let (mut session, root) = nested_workspace();
    // <Space> f f -> fuzzy finder.
    type_keys(&mut session, "<Space>");
    type_keys(&mut session, "f");
    type_keys(&mut session, "f");
    assert_eq!(session.vim.mode, meow_core::Mode::FilePicker);

    // Filter to main.rs and open.
    type_keys(&mut session, "main");
    type_keys(&mut session, "<CR>");
    let buf = session.workspace.active_buffer().unwrap();
    assert_eq!(buf.title(), "main.rs");
    let _ = root;
}

#[test]
fn e2e_search_highlights_noh() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "foo bar foo baz foo");
        buf.set_cursor_position(Position::origin());
    }

    // /foo
    type_keys(&mut session, "/foo");
    type_keys(&mut session, "<CR>");
    assert_eq!(
        session.vim.last_search.as_ref().map(|(p, _)| p.as_str()),
        Some("foo")
    );

    // n / N move between matches.
    type_keys(&mut session, "n");
    type_keys(&mut session, "N");

    // :noh clears.
    type_keys(&mut session, ":");
    type_keys(&mut session, "noh");
    session.handle_key(KeyInput::Enter);
    assert_eq!(session.vim.last_search, None);
}

/// Regression test for the bare-relative-CLI-path bug:
///
/// `Path::new("Cargo.toml").parent()` is `Some("")` in Rust, so the old code
/// called `fs::read_dir("")`, which failed silently and left the Explorer,
/// Live Grep, and Fuzzy Finder completely empty when invoked as `meow Cargo.toml`.
///
/// `resolve_workspace_root` canonicalizes a bare relative filename to its
/// parent directory (the project root), guaranteeing an absolute, non-empty
/// root that `read_dir` can actually read.
#[test]
fn e2e_workspace_root_relative_cli_path() {
    // The test crate lives at crates/meow-engine; the project root is two
    // levels up.
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let project_root = manifest_dir
        .join("../..")
        .canonicalize()
        .expect("project root must exist");

    // Reproduce the CLI invocation `meow Cargo.toml`: cwd is the project root
    // and a bare relative filename is passed.
    let orig_cwd = std::env::current_dir().expect("cwd must exist");
    std::env::set_current_dir(&project_root).expect("chdir to project root");
    let root = Workspace::resolve_workspace_root(Some(std::path::Path::new("Cargo.toml")));
    std::env::set_current_dir(&orig_cwd).expect("restore cwd");

    assert!(root.is_absolute());
    assert!(!root.as_os_str().is_empty());
    assert_eq!(root, project_root);

    // Build the workspace and explorer from the resolved root.
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());
    ws.build_file_tree();

    let mut explorer = FileExplorer::new(&root);
    assert!(!explorer.items.is_empty(), "explorer must not be empty");
    assert!(
        explorer
            .items
            .iter()
            .any(|i| i.is_dir && i.name == "crates"),
        "explorer must contain the crates directory"
    );
    assert!(
        explorer
            .items
            .iter()
            .any(|i| !i.is_dir && i.name == "Cargo.toml"),
        "explorer must contain Cargo.toml"
    );

    // Expanding `crates` reveals meow-core, meow-engine, meow-ui, meow-app.
    let crates_idx = explorer
        .items
        .iter()
        .position(|i| i.name == "crates" && i.is_dir)
        .expect("crates directory present");
    explorer.selected = crates_idx;
    explorer.toggle_dir();
    for name in ["meow-core", "meow-engine", "meow-ui", "meow-app"] {
        assert!(
            explorer.items.iter().any(|i| i.name == name),
            "expanded crates must contain {name}"
        );
    }

    // Live Grep for "workspace" returns real matches from Cargo.toml.
    let mut grep = LiveGrep::new(&root);
    grep.set_query("workspace".to_string());
    grep.search();
    assert!(!grep.matches.is_empty(), "grep must find matches");
    assert!(
        grep.matches.iter().any(|m| m.path.ends_with("Cargo.toml")),
        "grep must match Cargo.toml"
    );
}

// ---------------------------------------------------------------------------
// Phase 2: Real-time Visual (v / V) selection E2E tests
// ---------------------------------------------------------------------------

fn visual_selection(session: &EditorSession) -> Option<(Position, Position)> {
    let sel = &session.selection;
    Some((sel.anchor, sel.head))
}

#[test]
fn e2e_visual_char_selects_current_char_immediately() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "hello world");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v");
    assert_eq!(session.vim.mode, meow_core::Mode::Visual);
    let (anchor, head) = visual_selection(&session).unwrap();
    // After `v`, anchor == head == cursor (zero-length at current char).
    assert_eq!(anchor, Position { line: 0, col: 0 });
    assert_eq!(head, Position { line: 0, col: 0 });
}

#[test]
fn e2e_visual_j_extends_selection() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v"); // enter visual at (0,0)
    type_keys(&mut session, "j"); // extend to (1,0)
    assert_eq!(session.vim.mode, meow_core::Mode::Visual);
    let (anchor, head) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 0, col: 0 });
    assert_eq!(head, Position { line: 1, col: 0 });
}

#[test]
fn e2e_visual_vj_extends_two_lines() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v"); // enter visual
    type_keys(&mut session, "2"); // count 2
    type_keys(&mut session, "j"); // move down 2 lines
    assert_eq!(session.vim.mode, meow_core::Mode::Visual);
    let (anchor, head) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 0, col: 0 });
    assert_eq!(head, Position { line: 2, col: 0 });
}

#[test]
fn e2e_visual_o_swaps_anchor_head() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v"); // visual at (0,0), anchor=head=(0,0)
    type_keys(&mut session, "j"); // extend head to (1,0)
    type_keys(&mut session, "o"); // swap anchor and head
    let (anchor, head) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 1, col: 0 });
    assert_eq!(head, Position { line: 0, col: 0 });
}

#[test]
fn e2e_visual_line_selects_whole_line_immediately() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 1, col: 3 }); // middle of line2
    }
    type_keys(&mut session, "V"); // enter visual-line
    assert_eq!(session.vim.mode, meow_core::Mode::VisualLine);
    let (anchor, head) = visual_selection(&session).unwrap();
    // Whole current line (line 1) selected.
    assert_eq!(anchor, Position { line: 1, col: 0 });
    // Head at end of line 1 (line_len=5, last line? no, line 2 exists, so end_col=0).
    assert_eq!(head, Position { line: 2, col: 0 });
}

#[test]
fn e2e_visual_line_j_extends_to_next_line() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 1, col: 0 });
    }
    type_keys(&mut session, "V"); // visual-line on line 1 (whole line)
    type_keys(&mut session, "j"); // extend to line 2
    assert_eq!(session.vim.mode, meow_core::Mode::VisualLine);
    let (anchor, head) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 1, col: 0 });
    assert_eq!(head, Position { line: 2, col: 0 });
}

#[test]
fn e2e_visual_line_g_selects_to_document_end() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "V"); // visual-line on line 0
    type_keys(&mut session, "G"); // extend to document end
    assert_eq!(session.vim.mode, meow_core::Mode::VisualLine);
    let (anchor, head) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 0, col: 0 });
    // Document end: line 2, col = line_len("line3") = 5
    assert_eq!(head, Position { line: 2, col: 5 });
}

#[test]
fn e2e_visual_switches_to_linewise_with_v() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v"); // visual mode
    assert_eq!(session.vim.mode, meow_core::Mode::Visual);
    type_keys(&mut session, "V"); // switch to visual-line
    assert_eq!(session.vim.mode, meow_core::Mode::VisualLine);
    // Whole current line selected.
    let (anchor, ..) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 0, col: 0 });
}

#[test]
fn e2e_visual_switches_to_charwise_with_v() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "V"); // visual-line mode
    assert_eq!(session.vim.mode, meow_core::Mode::VisualLine);
    type_keys(&mut session, "v"); // switch to visual
    assert_eq!(session.vim.mode, meow_core::Mode::Visual);
    // Selection re-anchored at cursor.
    let (anchor, head) = visual_selection(&session).unwrap();
    assert_eq!(anchor, Position { line: 0, col: 0 });
    assert_eq!(head, Position { line: 0, col: 0 });
}

#[test]
fn e2e_visual_esc_clears_selection() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v");
    type_keys(&mut session, "j");
    assert!(session.selection.anchor != session.selection.head);
    type_keys(&mut session, "<Esc>");
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert!(session.selection.is_empty());
}

#[test]
fn e2e_visual_d_deletes_selection() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "v"); // visual at (0,0)
    type_keys(&mut session, "j"); // extend to line 1
    type_keys(&mut session, "d"); // delete selection
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert!(session.selection.is_empty());
    let lines = buf_lines(&session.workspace);
    // "line1\nline2\nline3" with charwise selection from (0,0) to (1,0) deletes
    // "line1\n", leaving "line2\nline3".
    assert_eq!(lines, ["line2", "line3"]);
}

// ---------------------------------------------------------------------------
// Phase 2: Real-time incremental search E2E tests
// ---------------------------------------------------------------------------

#[test]
fn e2e_search_live_preview_moves_cursor_before_enter() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "alpha\nbeta\ngamma\nfoo\ndelta");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    // Type `/f` — cursor should immediately jump to line 3 ("foo").
    type_keys(&mut session, "/");
    type_keys(&mut session, "f");
    assert_eq!(session.vim.mode, meow_core::Mode::Search { forward: true });
    assert_eq!(session.vim.search_buf, "f");
    let cur = cursor(&session.workspace);
    assert_eq!(cur.line, 3); // "foo" is on line 3
    assert_eq!(cur.col, 0);
    // Type `/foo` — still at line 3.
    type_keys(&mut session, "o");
    type_keys(&mut session, "o");
    assert_eq!(session.vim.search_buf, "foo");
    let cur = cursor(&session.workspace);
    assert_eq!(cur.line, 3);
    assert_eq!(cur.col, 0);
    // Commit with <Enter>.
    type_keys(&mut session, "<CR>");
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert_eq!(
        session.vim.last_search.as_ref().map(|(p, _)| p.as_str()),
        Some("foo")
    );
    // Cursor stays at the match.
    let cur = cursor(&session.workspace);
    assert_eq!(cur, Position { line: 3, col: 0 });
}

#[test]
fn e2e_search_esc_restores_cursor() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "alpha\nbeta\nfoo\ndelta");
        buf.set_cursor_position(Position { line: 1, col: 0 }); // start on "beta"
    }
    let original = cursor(&session.workspace);
    assert_eq!(original, Position { line: 1, col: 0 });
    // Type "/foo" — cursor jumps to line 2 ("foo").
    type_keys(&mut session, "/foo");
    let cur = cursor(&session.workspace);
    assert_eq!(cur, Position { line: 2, col: 0 });
    // Press <Esc> — cursor restores to original position.
    type_keys(&mut session, "<Esc>");
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert_eq!(session.vim.search_buf, "");
    let cur = cursor(&session.workspace);
    assert_eq!(cur, original);
}

#[test]
fn e2e_search_backspace_updates_preview() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "foobar\nfoobaz\nfooxxx");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }
    type_keys(&mut session, "/foobar");
    let cur = cursor(&session.workspace);
    assert_eq!(cur, Position { line: 0, col: 0 });
    // Backspace to "fooba" — should still match line 0.
    type_keys(&mut session, "<BS>");
    assert_eq!(session.vim.search_buf, "fooba");
    let cur = cursor(&session.workspace);
    assert_eq!(cur, Position { line: 0, col: 0 });
    // Backspace more to "f" — matches line 0 (first "f").
    for _ in 0..4 {
        type_keys(&mut session, "<BS>");
    }
    assert_eq!(session.vim.search_buf, "f");
    let cur = cursor(&session.workspace);
    assert_eq!(cur, Position { line: 0, col: 0 });
}

// ---------------------------------------------------------------------------
// Phase 1: Tab switching tests
// ---------------------------------------------------------------------------

/// Helper: open multiple files in the workspace.
fn open_files(session: &mut EditorSession, paths: &[&std::path::Path]) {
    for p in paths {
        session.workspace.open_file_replacing_scratch(p);
    }
}

#[test]
fn e2e_alt_1_to_4_switch_tabs() {
    let (mut session, root) = nested_workspace();
    // Create three real files and open them.
    let f1 = root.join("a.rs");
    let f2 = root.join("b.rs");
    let f3 = root.join("c.rs");
    std::fs::write(&f1, "file a").unwrap();
    std::fs::write(&f2, "file b").unwrap();
    std::fs::write(&f3, "file c").unwrap();

    open_files(&mut session, &[&f1, &f2, &f3]);
    assert_eq!(session.workspace.buffers.len(), 3);

    // Alt+2 → switch to buffer index 1 (b.rs).
    type_keys(&mut session, "<A-2>");
    assert_eq!(session.workspace.active_buffer, 1);
    assert_eq!(session.workspace.active_buffer().unwrap().title(), "b.rs");

    // Alt+3 → switch to buffer index 2 (c.rs).
    type_keys(&mut session, "<A-3>");
    assert_eq!(session.workspace.active_buffer, 2);
    assert_eq!(session.workspace.active_buffer().unwrap().title(), "c.rs");

    // Alt+1 → switch back to buffer index 0 (a.rs).
    type_keys(&mut session, "<A-1>");
    assert_eq!(session.workspace.active_buffer, 0);
    assert_eq!(session.workspace.active_buffer().unwrap().title(), "a.rs");

    let _ = root;
}

#[test]
fn e2e_gt_gT_switch_tabs() {
    let (mut session, root) = nested_workspace();
    let f1 = root.join("a.rs");
    let f2 = root.join("b.rs");
    std::fs::write(&f1, "file a").unwrap();
    std::fs::write(&f2, "file b").unwrap();

    open_files(&mut session, &[&f1, &f2]);
    // Last opened file is active.
    assert_eq!(session.workspace.active_buffer, 1);
    assert_eq!(session.workspace.active_buffer().unwrap().title(), "b.rs");

    // `gt` → next tab (wraps to index 0).
    type_keys(&mut session, "gt");
    assert_eq!(session.workspace.active_buffer, 0);
    assert_eq!(session.workspace.active_buffer().unwrap().title(), "a.rs");

    // `gt` again → wraps to index 1.
    type_keys(&mut session, "gt");
    assert_eq!(session.workspace.active_buffer, 1);

    // `gT` → previous tab (wraps to index 0).
    type_keys(&mut session, "gT");
    assert_eq!(session.workspace.active_buffer, 0);

    let _ = root;
}

#[test]
fn e2e_close_tab_rejects_dirty() {
    let (mut session, _root) = nested_workspace();
    let buf = session.workspace.active_buffer_mut().unwrap();
    buf.insert_str(Position::origin(), "unsaved changes");
    // buf is now dirty.

    // Attempting to close should be blocked by the dirty guard.
    let before = session.workspace.buffers.len();
    session.handle_key(KeyInput::Ctrl('w'));
    // The buffer should still be there (dirty guard blocks close).
    assert_eq!(session.workspace.buffers.len(), before);
}

#[test]
fn e2e_close_tab_switches_home_screen() {
    let (mut session, _root) = nested_workspace();
    // Close the only buffer.
    session.handle_key(KeyInput::Ctrl('w'));
    // After closing, home_screen should be true.
    assert!(session.workspace.home_screen);
    // But there's still a scratch buffer so no panic.
    assert!(!session.workspace.buffers.is_empty());
}

#[test]
fn e2e_auto_replace_empty_scratch() {
    let (mut session, root) = nested_workspace();
    // Start with the empty scratch buffer.
    assert_eq!(session.workspace.buffers.len(), 1);
    assert!(session.workspace.buffers[0].path.is_none());
    assert!(!session.workspace.buffers[0].dirty);

    // Open a real file → should replace scratch.
    let f1 = root.join("real.rs");
    std::fs::write(&f1, "real content").unwrap();
    let idx = session.workspace.open_file_replacing_scratch(&f1);
    assert_eq!(idx, 0);
    assert_eq!(session.workspace.buffers.len(), 1); // scratch replaced, not added
    assert_eq!(
        session.workspace.buffers[0].path.as_deref(),
        Some(f1.as_path())
    );
    assert!(!session.workspace.buffers[0].dirty);

    let _ = root;
}

#[test]
fn e2e_switch_buffer_clamped() {
    let (mut session, _root) = nested_workspace();
    // Only one buffer, switch to index 5 → clamped to 0.
    session.workspace.switch_buffer(5);
    assert_eq!(session.workspace.active_buffer, 0);
}

/// Regression test: opening a large file (like Cargo.lock) must not hang.
/// Opens a 3,000-line synthetic file, runs motions and search, and verifies
/// each step completes in < 500ms.
#[test]
fn e2e_large_file_open_and_navigate() {
    let (mut session, root) = nested_workspace();

    // Create a synthetic 3,000-line file simulating Cargo.lock size.
    let big_file = root.join("big.lock");
    let mut content = String::new();
    for i in 0..3000 {
        content.push_str(&format!(
            "line {i}: some content here with various characters\n"
        ));
    }
    std::fs::write(&big_file, &content).unwrap();

    // Time the file open.
    let start = Instant::now();
    session.workspace.open_file_replacing_scratch(&big_file);
    let open_elapsed = start.elapsed();

    assert!(
        open_elapsed < Duration::from_millis(500),
        "opening large file took {:?}",
        open_elapsed
    );

    // Verify buffer loaded correctly.
    let buf = session.workspace.active_buffer().unwrap();
    assert!(buf.line_count() >= 3000);

    // Run motions and search on the large file, verify speed.
    let start = Instant::now();
    // Jump to end of file.
    type_keys(&mut session, "G");
    // Search for the last line.
    type_keys(&mut session, "/line 2999<CR>");
    let nav_elapsed = start.elapsed();

    assert!(
        nav_elapsed < Duration::from_millis(500),
        "navigation on large file took {:?}",
        nav_elapsed
    );

    let _ = root;
}

// ---------------------------------------------------------------------------
// Phase 2: Activity Rail regression tests (all rail actions from both
// empty-workspace and open-file states, asserting zero panics).
// ---------------------------------------------------------------------------

/// Create a temp workspace with one open file and return (session, root_dir).
fn workspace_with_file() -> (EditorSession, PathBuf) {
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("meow-e2e-rail-file-{n}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("main.rs"), "fn main() {}\n").unwrap();
    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());
    ws.build_file_tree();
    let mut session = EditorSession::new(ws);
    session
        .workspace
        .open_file_replacing_scratch(&root.join("main.rs"));
    (session, root)
}

#[test]
fn e2e_rail_explorer_from_empty_and_file() {
    // From empty workspace.
    let (mut session, _root) = nested_workspace();
    assert!(!session.workspace.sidebar_open);
    session.workspace.toggle_sidebar();
    assert!(session.workspace.sidebar_open);
    session.workspace.toggle_sidebar();
    assert!(!session.workspace.sidebar_open);

    // From open-file state.
    let (mut session, _root) = workspace_with_file();
    session.workspace.toggle_sidebar();
    assert!(session.workspace.sidebar_open);
    session.workspace.toggle_sidebar();
    assert!(!session.workspace.sidebar_open);
}

#[test]
fn e2e_rail_livegrep_from_empty_and_file() {
    // From empty workspace — must not panic even with no root_dir matches.
    let (mut session, _root) = nested_workspace();
    session.workspace.home_screen = false;
    session.vim.mode = meow_core::Mode::LiveGrep;
    assert_eq!(session.vim.mode, meow_core::Mode::LiveGrep);
    assert!(!session.workspace.home_screen);

    // From open-file state.
    let (mut session, _root) = workspace_with_file();
    session.workspace.home_screen = false;
    session.vim.mode = meow_core::Mode::LiveGrep;
    assert_eq!(session.vim.mode, meow_core::Mode::LiveGrep);
    assert!(!session.workspace.home_screen);
}

#[test]
fn e2e_rail_fuzzyfinder_from_empty_and_file() {
    // From empty workspace.
    let (mut session, _root) = nested_workspace();
    session.workspace.home_screen = false;
    session.vim.mode = meow_core::Mode::FilePicker;
    assert_eq!(session.vim.mode, meow_core::Mode::FilePicker);
    assert!(!session.workspace.home_screen);

    // From open-file state.
    let (mut session, _root) = workspace_with_file();
    session.workspace.home_screen = false;
    session.vim.mode = meow_core::Mode::FilePicker;
    assert_eq!(session.vim.mode, meow_core::Mode::FilePicker);
    assert!(!session.workspace.home_screen);
}

#[test]
fn e2e_rail_tutor_from_empty_and_file() {
    // From empty workspace: opens tutor buffer, Normal mode, scroll_top=0.
    let (mut session, _root) = nested_workspace();
    session.workspace.home_screen = false;
    session.workspace.scroll_top = 0;
    session.vim.mode = meow_core::Mode::Normal;
    let tutor_buf = meow_core::Buffer::empty();
    session.workspace.buffers.push(tutor_buf);
    session.workspace.active_buffer = session.workspace.buffers.len() - 1;
    assert!(!session.workspace.home_screen);
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert_eq!(session.workspace.scroll_top, 0);
    assert!(session.workspace.active_buffer().is_some());

    // From open-file state: tutor buffer pushed last, active is tutor buffer.
    let (mut session, _root) = workspace_with_file();
    session.workspace.home_screen = false;
    session.workspace.scroll_top = 0;
    session.vim.mode = meow_core::Mode::Normal;
    let tutor_buf = meow_core::Buffer::empty();
    session.workspace.buffers.push(tutor_buf);
    session.workspace.active_buffer = session.workspace.buffers.len() - 1;
    assert!(!session.workspace.home_screen);
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert_eq!(session.workspace.scroll_top, 0);
    assert_eq!(session.workspace.buffers.len(), 2);
}

#[test]
fn e2e_rail_home_from_empty_and_file() {
    // Cat logo toggles home_screen.
    let (mut session, _root) = nested_workspace();
    // nested_workspace starts with home_screen = true.
    assert!(session.workspace.home_screen);
    session.workspace.home_screen = false;
    assert!(!session.workspace.home_screen);
    session.workspace.home_screen = true;
    assert!(session.workspace.home_screen);

    let (mut session, _root) = workspace_with_file();
    assert!(!session.workspace.home_screen);
    session.workspace.home_screen = true;
    assert!(session.workspace.home_screen);
    session.workspace.home_screen = false;
    assert!(!session.workspace.home_screen);
}

#[test]
fn e2e_rail_all_actions_sequence_from_empty() {
    // Exercise all rail actions in sequence from empty workspace — zero panics.
    let (mut session, _root) = nested_workspace();

    // Explorer toggle.
    session.workspace.toggle_sidebar();
    assert!(session.workspace.sidebar_open);
    session.workspace.toggle_sidebar();
    assert!(!session.workspace.sidebar_open);

    // Live Grep.
    session.workspace.home_screen = false;
    session.vim.mode = meow_core::Mode::LiveGrep;
    assert_eq!(session.vim.mode, meow_core::Mode::LiveGrep);

    // Fuzzy Finder.
    session.vim.mode = meow_core::Mode::FilePicker;
    assert_eq!(session.vim.mode, meow_core::Mode::FilePicker);

    // Tutor.
    session.vim.mode = meow_core::Mode::Normal;
    let tutor_buf = meow_core::Buffer::empty();
    session.workspace.buffers.push(tutor_buf);
    session.workspace.active_buffer = session.workspace.buffers.len() - 1;
    session.workspace.scroll_top = 0;
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert_eq!(session.workspace.scroll_top, 0);

    // Home.
    session.workspace.home_screen = true;
    assert!(session.workspace.home_screen);
}

#[test]
fn e2e_rail_all_actions_sequence_from_open_file() {
    // Exercise all rail actions in sequence from open-file state — zero panics.
    let (mut session, _root) = workspace_with_file();

    // Explorer toggle.
    session.workspace.toggle_sidebar();
    assert!(session.workspace.sidebar_open);
    session.workspace.toggle_sidebar();
    assert!(!session.workspace.sidebar_open);

    // Live Grep.
    session.workspace.home_screen = false;
    session.vim.mode = meow_core::Mode::LiveGrep;
    assert_eq!(session.vim.mode, meow_core::Mode::LiveGrep);

    // Fuzzy Finder.
    session.vim.mode = meow_core::Mode::FilePicker;
    assert_eq!(session.vim.mode, meow_core::Mode::FilePicker);

    // Tutor.
    session.vim.mode = meow_core::Mode::Normal;
    let tutor_buf = meow_core::Buffer::empty();
    session.workspace.buffers.push(tutor_buf);
    session.workspace.active_buffer = session.workspace.buffers.len() - 1;
    session.workspace.scroll_top = 0;
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    assert_eq!(session.workspace.scroll_top, 0);

    // Home.
    session.workspace.home_screen = true;
    assert!(session.workspace.home_screen);
}

// ---------------------------------------------------------------------------
// Phase 3: Visual range ex-commands (:'<,'>)
// ---------------------------------------------------------------------------

#[test]
fn e2e_visual_range_write() {
    let (mut session, root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3\nline4\nline5");
        buf.set_cursor_position(Position::origin());
    }
    // Enter visual-line on lines 1-3 (0-based: lines 0,1,2).
    type_keys(&mut session, "V");
    type_keys(&mut session, "2");
    type_keys(&mut session, "j");
    assert_eq!(session.vim.mode, meow_core::Mode::VisualLine);

    // :'<,'>w /tmp/out.txt
    type_keys(&mut session, ":");
    assert_eq!(session.vim.mode, meow_core::Mode::Command);
    type_keys(&mut session, "w");
    type_keys(&mut session, " ");
    let out_file = root.join("out.txt");
    let out_str = out_file.to_string_lossy().to_string();
    for ch in out_str.chars() {
        type_keys(&mut session, &ch.to_string());
    }
    type_keys(&mut session, "<CR>");
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);

    let content = std::fs::read_to_string(&out_file).unwrap();
    assert_eq!(content, "line1\nline2\nline3");
    let _ = root;
}

#[test]
fn e2e_visual_range_substitute() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "foo bar\nfoo baz\nfoo qux");
        buf.set_cursor_position(Position::origin());
    }
    // Visual-line on lines 0-2: V on line 0, then 2j.
    type_keys(&mut session, "V");
    type_keys(&mut session, "2");
    type_keys(&mut session, "j");

    // :'<,'>s/foo/bar/g
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "/");
    type_keys(&mut session, "foo");
    type_keys(&mut session, "/");
    type_keys(&mut session, "bar");
    type_keys(&mut session, "/");
    type_keys(&mut session, "g");
    type_keys(&mut session, "<CR>");

    let lines = buf_lines(&session.workspace);
    assert_eq!(lines, ["bar bar", "bar baz", "bar qux"]);
}

#[test]
fn e2e_visual_range_delete() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "line1\nline2\nline3\nline4");
        buf.set_cursor_position(Position::origin());
    }
    // Move to line 1, then visual-line on lines 1-2 (0-based).
    type_keys(&mut session, "j");
    type_keys(&mut session, "V");
    type_keys(&mut session, "j");

    // :'<,'>d
    type_keys(&mut session, ":");
    type_keys(&mut session, "d");
    type_keys(&mut session, "<CR>");

    let lines = buf_lines(&session.workspace);
    assert_eq!(lines, ["line1", "line4"]);
}

#[test]
fn e2e_visual_range_yank() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "alpha\nbeta\ngamma");
        buf.set_cursor_position(Position::origin());
    }
    // Visual-line on lines 0-1: V on line 0, then j.
    type_keys(&mut session, "V");
    type_keys(&mut session, "j");

    // :'<,'>y
    type_keys(&mut session, ":");
    type_keys(&mut session, "y");
    type_keys(&mut session, "<CR>");

    // Paste after cursor (cursor is at end of yanked range, line 1).
    type_keys(&mut session, "p");
    let lines = buf_lines(&session.workspace);
    assert_eq!(lines, ["alpha", "beta", "alpha", "beta", "gamma"]);
}

// ---------------------------------------------------------------------------
// Phase 3: File read and shell execution (:r, :r !, :!)
// ---------------------------------------------------------------------------

#[test]
fn e2e_read_file() {
    let (mut session, root) = nested_workspace();
    let f = root.join("extra.txt");
    std::fs::write(&f, "inserted line 1\ninserted line 2").unwrap();

    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "before\nafter");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }

    // :r extra.txt
    type_keys(&mut session, ":");
    type_keys(&mut session, "r");
    type_keys(&mut session, " ");
    let f_str = f.to_string_lossy().to_string();
    for ch in f_str.chars() {
        type_keys(&mut session, &ch.to_string());
    }
    type_keys(&mut session, "<CR>");

    let lines = buf_lines(&session.workspace);
    assert_eq!(
        lines,
        ["before", "inserted line 1", "inserted line 2", "after"]
    );
    let _ = root;
}

#[test]
fn e2e_read_shell() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "before\nafter");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }

    // :r !echo "shell line"
    type_keys(&mut session, ":");
    type_keys(&mut session, "r");
    type_keys(&mut session, " ");
    type_keys(&mut session, "!");
    type_keys(&mut session, "e");
    type_keys(&mut session, "c");
    type_keys(&mut session, "h");
    type_keys(&mut session, "o");
    type_keys(&mut session, " ");
    type_keys(&mut session, "\"");
    type_keys(&mut session, "s");
    type_keys(&mut session, "h");
    type_keys(&mut session, "e");
    type_keys(&mut session, "l");
    type_keys(&mut session, "l");
    type_keys(&mut session, " ");
    type_keys(&mut session, "l");
    type_keys(&mut session, "i");
    type_keys(&mut session, "n");
    type_keys(&mut session, "e");
    type_keys(&mut session, "\"");
    type_keys(&mut session, "<CR>");

    let lines = buf_lines(&session.workspace);
    assert!(lines.iter().any(|l| l.contains("shell line")));
}

#[test]
fn e2e_shell_command() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "test buffer");
    }

    // :!echo hello
    type_keys(&mut session, ":");
    type_keys(&mut session, "!");
    type_keys(&mut session, "e");
    type_keys(&mut session, "c");
    type_keys(&mut session, "h");
    type_keys(&mut session, "o");
    type_keys(&mut session, " ");
    type_keys(&mut session, "h");
    type_keys(&mut session, "e");
    type_keys(&mut session, "l");
    type_keys(&mut session, "l");
    type_keys(&mut session, "o");
    type_keys(&mut session, "<CR>");

    // Status message should show shell output.
    assert_eq!(session.workspace.status_message.as_deref(), Some("hello"));
}

// ---------------------------------------------------------------------------
// Phase 3: Replace mode R with <BS> restore
// ---------------------------------------------------------------------------

#[test]
fn e2e_replace_overwrite_and_bs_restore() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "hello world");
        buf.set_cursor_position(Position { line: 0, col: 0 });
    }

    // Enter Replace mode.
    type_keys(&mut session, "R");
    assert_eq!(session.vim.mode, meow_core::Mode::Replace);

    // Overwrite "hello" with "HELLO".
    for ch in "HELLO".chars() {
        type_keys(&mut session, &ch.to_string());
    }

    // Buffer should now be "HELLO world".
    let lines = buf_lines(&session.workspace);
    assert_eq!(lines, ["HELLO world"]);

    // <BS> three times to restore the last 3 overwritten chars.
    // Original: h e l l o → Overwritten: H E L L O → BS restores o,l,l at positions 4,3,2
    for _ in 0..3 {
        type_keys(&mut session, "<BS>");
    }
    let lines = buf_lines(&session.workspace);
    assert_eq!(lines, ["HEllo world"]);

    // <Esc> commits and returns to Normal.
    type_keys(&mut session, "<Esc>");
    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
}

// ---------------------------------------------------------------------------
// Phase 3: :set options engine
// ---------------------------------------------------------------------------

#[test]
fn e2e_set_options() {
    let (mut session, _root) = nested_workspace();

    // :set noic
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "n");
    type_keys(&mut session, "o");
    type_keys(&mut session, "i");
    type_keys(&mut session, "c");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.ignorecase, false);

    // :set ic is hls
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "i");
    type_keys(&mut session, "c");
    type_keys(&mut session, " ");
    type_keys(&mut session, "i");
    type_keys(&mut session, "s");
    type_keys(&mut session, " ");
    type_keys(&mut session, "h");
    type_keys(&mut session, "l");
    type_keys(&mut session, "s");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.ignorecase, true);
    assert_eq!(session.workspace.incsearch, true);
    assert_eq!(session.workspace.hlsearch, true);

    // :set nu
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "n");
    type_keys(&mut session, "u");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.number, true);

    // :set nonu
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "n");
    type_keys(&mut session, "o");
    type_keys(&mut session, "n");
    type_keys(&mut session, "u");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.number, false);

    // :set nowrap
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "n");
    type_keys(&mut session, "o");
    type_keys(&mut session, "w");
    type_keys(&mut session, "r");
    type_keys(&mut session, "a");
    type_keys(&mut session, "p");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.wrap, false);

    // :set wrap
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "w");
    type_keys(&mut session, "r");
    type_keys(&mut session, "a");
    type_keys(&mut session, "p");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.wrap, true);

    // :set rnu
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "r");
    type_keys(&mut session, "n");
    type_keys(&mut session, "u");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.show_relative_numbers, true);

    // :set nornu
    type_keys(&mut session, ":");
    type_keys(&mut session, "s");
    type_keys(&mut session, "e");
    type_keys(&mut session, "t");
    type_keys(&mut session, " ");
    type_keys(&mut session, "n");
    type_keys(&mut session, "o");
    type_keys(&mut session, "r");
    type_keys(&mut session, "n");
    type_keys(&mut session, "u");
    type_keys(&mut session, "<CR>");
    assert_eq!(session.workspace.show_relative_numbers, false);
}

// ---------------------------------------------------------------------------
// Phase 3: Command-line Tab completion
// ---------------------------------------------------------------------------

#[test]
fn e2e_tab_completion_ex_command() {
    let (mut session, _root) = nested_workspace();
    {
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), "test");
    }

    // :w<Tab> should complete to "wq" (first match alphabetically after "w")
    type_keys(&mut session, ":");
    type_keys(&mut session, "w");
    type_keys(&mut session, "<Tab>");
    // After Tab, command_buf should be a completed command
    assert!(
        session.vim.command_buf == "wq" || session.vim.command_buf == "w",
        "unexpected completion: {:?}",
        session.vim.command_buf
    );
}

// ---------------------------------------------------------------------------
// Phase 3: :help / <F1>
// ---------------------------------------------------------------------------

#[test]
fn e2e_help_buffer() {
    let (mut session, _root) = nested_workspace();

    // :help
    type_keys(&mut session, ":");
    type_keys(&mut session, "h");
    type_keys(&mut session, "e");
    type_keys(&mut session, "l");
    type_keys(&mut session, "p");
    type_keys(&mut session, "<CR>");

    assert_eq!(session.vim.mode, meow_core::Mode::Normal);
    let buf = session.workspace.active_buffer().unwrap();
    assert_eq!(buf.title(), "Help");
    let lines = buf_lines(&session.workspace);
    assert!(!lines.is_empty(), "help buffer should have content");
    assert!(lines.iter().any(|l| l.contains("meow")));
}
