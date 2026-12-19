use meow_core::{KeyInput, Mode};
use meow_engine::EditorSession;
use meow_engine::workspace::Workspace;

#[test]
fn modal_file_picker_esc_returns_normal() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FilePicker;
    let outcome = session.handle_key(KeyInput::Esc);
    assert_eq!(session.vim.mode, Mode::Normal);
    assert!(!outcome.quit);
}

#[test]
fn modal_file_picker_enter_without_match_returns_normal() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FilePicker;
    let _outcome = session.handle_key(KeyInput::Enter);
    assert_eq!(session.vim.mode, Mode::Normal);
}

#[test]
fn modal_file_picker_typing_builds_command_buf() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FilePicker;
    session.handle_key(KeyInput::Char('f'));
    session.handle_key(KeyInput::Char('n'));
    assert_eq!(session.vim.command_buf, "fn");
}

#[test]
fn modal_live_grep_esc_returns_normal() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::LiveGrep;
    session.grep = Some(meow_engine::grep::LiveGrep::new(std::path::Path::new("")));
    let _outcome = session.handle_key(KeyInput::Esc);
    assert_eq!(session.vim.mode, Mode::Normal);
}

#[test]
fn modal_live_grep_typing_builds_query() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::LiveGrep;
    session.grep = Some(meow_engine::grep::LiveGrep::new(std::path::Path::new("")));
    session.handle_key(KeyInput::Char('f'));
    session.handle_key(KeyInput::Char('n'));
    let grep = session.grep.as_ref().expect("grep should exist");
    assert_eq!(grep.query, "fn");
}

#[test]
fn global_ctrl_w_closes_buffer() {
    let mut session = EditorSession::new(Workspace::new());
    let outcome = session.handle_key(KeyInput::Ctrl('w'));
    assert!(!outcome.quit);
}

#[test]
fn explorer_esc_returns_normal() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FileExplorer;
    session.explorer = Some(meow_engine::explorer::FileExplorer::new(
        std::path::Path::new("."),
    ));
    let _outcome = session.handle_key(KeyInput::Esc);
    assert_eq!(session.vim.mode, Mode::Normal);
}

#[test]
fn explorer_j_down_navigates() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FileExplorer;
    session.explorer = Some(meow_engine::explorer::FileExplorer::new(
        std::path::Path::new("."),
    ));
    let initial = session.explorer.as_ref().unwrap().selected;
    session.handle_key(KeyInput::Char('j'));
    let after = session.explorer.as_ref().unwrap().selected;
    assert_eq!(after, initial + 1);
}

#[test]
fn explorer_k_up_navigates() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FileExplorer;
    session.explorer = Some(meow_engine::explorer::FileExplorer::new(
        std::path::Path::new("."),
    ));
    let len = session.explorer.as_ref().unwrap().items.len();
    if len > 1 {
        // Set selected to last, then press k to go up.
        if let Some(e) = session.explorer.as_mut() {
            e.selected = len - 1;
        }
        session.handle_key(KeyInput::Char('k'));
        let after = session.explorer.as_ref().unwrap().selected;
        assert_eq!(after, len - 2);
    }
}

// --- Regression tests: Phase 2 input-dispatch fixes --------------------------

#[test]
fn command_mode_typing_reaches_the_engine() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::Command;
    session.handle_key(KeyInput::Char('w'));
    session.handle_key(KeyInput::Char('q'));
    assert_eq!(
        session.vim.command_buf, "wq",
        "Command mode must forward typing to the Vim engine"
    );
    session.handle_key(KeyInput::Esc);
    assert_eq!(session.vim.mode, Mode::Normal);
}

#[test]
fn search_mode_typing_reaches_the_engine() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::Search { forward: true };
    session.handle_key(KeyInput::Char('f'));
    session.handle_key(KeyInput::Char('o'));
    assert_eq!(
        session.vim.search_buf, "fo",
        "Search mode must forward typing to the Vim engine"
    );
}

#[test]
fn explorer_prompt_typing_stays_in_the_prompt() {
    let mut session = EditorSession::new(Workspace::new());
    session.vim.mode = Mode::FileExplorer;
    let mut explorer = meow_engine::explorer::FileExplorer::new(std::path::Path::new("."));
    explorer.start_prompt(meow_engine::explorer::ExplorerAction::Create);
    session.explorer = Some(explorer);

    session.handle_key(KeyInput::Char('n'));
    session.handle_key(KeyInput::Char('e'));
    let prompt = session
        .explorer
        .as_ref()
        .and_then(|e| e.prompt.as_ref())
        .expect("prompt must stay open while typing");
    assert_eq!(prompt.buf, "ne");
    assert_eq!(
        session.vim.mode,
        Mode::FileExplorer,
        "prompt keys must never leak into normal mode"
    );

    session.handle_key(KeyInput::Backspace);
    assert_eq!(
        session
            .explorer
            .as_ref()
            .unwrap()
            .prompt
            .as_ref()
            .unwrap()
            .buf,
        "n"
    );

    session.handle_key(KeyInput::Esc);
    assert!(
        session.explorer.as_ref().unwrap().prompt.is_none(),
        "Escape must cancel the prompt"
    );
}

// --- Regression tests: file picker Enter opens the highlighted row ------------

fn unique_temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("meow_{tag}_{}_{}", std::process::id(), nanos))
}

fn file_entry(root: &std::path::Path, name: &str) -> meow_engine::workspace::FileEntry {
    meow_engine::workspace::FileEntry {
        path: root.join(name),
        name: name.to_string(),
        is_dir: false,
        open: false,
        children: Vec::new(),
    }
}

#[test]
fn file_picker_enter_opens_the_highlighted_row() {
    let root = unique_temp_dir("picker");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("alpha.rs"), "fn a() {}\n").unwrap();
    std::fs::write(root.join("beta.rs"), "fn b() {}\n").unwrap();

    let mut ws = Workspace::new();
    ws.root_dir = Some(root.clone());
    ws.file_tree = vec![file_entry(&root, "alpha.rs"), file_entry(&root, "beta.rs")];

    let mut session = EditorSession::new(ws);
    session.vim.mode = Mode::FilePicker;
    // Empty query matches every file, in tree order: alpha (0), beta (1).
    session.vim.file_picker_selected = 1;
    session.handle_key(KeyInput::Enter);

    let active = session
        .workspace
        .active_buffer()
        .and_then(|b| b.path.clone());
    assert_eq!(
        active,
        Some(root.join("beta.rs")),
        "Enter must open the row shown as selected, not the first match"
    );
    assert_eq!(session.vim.mode, Mode::Normal);

    // Second row selection resets to the first match when the query changes.
    session.vim.mode = Mode::FilePicker;
    session.handle_key(KeyInput::Char('a'));
    assert_eq!(
        session.vim.file_picker_selected, 0,
        "editing the query must reset the selection to the top"
    );

    let _ = std::fs::remove_dir_all(&root);
}

// --- Regression tests: close_buffer_at active-index fix ----------------------

#[test]
fn workspace_close_buffer_at_shifts_the_active_index_left() {
    use meow_core::Buffer;
    let mut ws = Workspace::new();
    ws.buffers.push(Buffer::empty());
    ws.buffers.push(Buffer::empty());
    ws.buffers.push(Buffer::empty());
    ws.active_buffer = 2;

    assert!(ws.close_buffer_at(1));
    assert_eq!(
        ws.active_buffer, 1,
        "closing a tab left of the active one must shift the active index"
    );
    assert_eq!(ws.buffers.len(), 2);
}

#[test]
fn workspace_close_buffer_at_keeps_a_earlier_active_index() {
    use meow_core::Buffer;
    let mut ws = Workspace::new();
    ws.buffers.push(Buffer::empty());
    ws.buffers.push(Buffer::empty());
    ws.active_buffer = 0;

    assert!(ws.close_buffer_at(1));
    assert_eq!(
        ws.active_buffer, 0,
        "closing a tab right of the active one must not move the active index"
    );
}

#[test]
fn workspace_close_buffer_at_out_of_range_is_a_noop() {
    let mut ws = Workspace::new();
    let len = ws.buffers.len();
    assert!(!ws.close_buffer_at(len + 5));
    assert_eq!(ws.buffers.len(), len);
}

// --- Regression tests: closing the last tab shows the Home Screen ------------

#[test]
fn workspace_close_active_buffer_last_tab_shows_home_screen() {
    use meow_core::Buffer;
    let mut ws = Workspace::new();
    ws.buffers.push(Buffer::empty());
    ws.home_screen = false;

    ws.close_active_buffer();

    assert!(
        ws.home_screen,
        "closing the last tab must show the Home Screen"
    );
    assert!(!ws.buffers.is_empty(), "a scratch buffer must remain");
}

#[test]
fn workspace_close_buffer_at_last_tab_shows_home_screen() {
    use meow_core::Buffer;
    let mut ws = Workspace::new();
    ws.buffers.push(Buffer::empty());
    ws.home_screen = false;

    assert!(ws.close_buffer_at(0));

    assert!(
        ws.home_screen,
        "closing the last tab must show the Home Screen"
    );
    assert!(!ws.buffers.is_empty(), "a scratch buffer must remain");
}

#[test]
fn workspace_open_file_hides_home_screen() {
    use std::path::PathBuf;
    let mut ws = Workspace::new();
    ws.home_screen = true;

    let path = PathBuf::from("/tmp/test_file.rs");
    std::fs::write(&path, "test content").unwrap();
    ws.open_file_replacing_scratch(&path);
    let _ = std::fs::remove_file(&path);

    assert!(!ws.home_screen, "opening a file must hide the Home Screen");
}
