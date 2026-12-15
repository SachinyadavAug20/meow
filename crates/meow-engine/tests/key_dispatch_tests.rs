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
    let outcome = session.handle_key(KeyInput::Enter);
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
    let outcome = session.handle_key(KeyInput::Esc);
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
