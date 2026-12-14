use meow_core::{KeyInput, Position};
use meow_engine::{EditorSession, explorer::FileExplorer, grep::LiveGrep, workspace::Workspace};
use std::path::PathBuf;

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
    type_keys(&mut session, "<Esc>"); // ensure normal
    type_keys(&mut session, "<C-f>"); // re-open explorer
    type_keys(&mut session, "j"); // src
    type_keys(&mut session, "<CR>"); // expand src
    type_keys(&mut session, "a"); // create prompt
    type_keys(&mut session, "newfile.rs");
    type_keys(&mut session, "<CR>");
    assert!(root.join("src/newfile.rs").exists());

    // Rename with `r` (clear the prefilled name first).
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
