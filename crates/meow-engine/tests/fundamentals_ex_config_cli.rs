//! V10.1 Pre-Launch Fundamentals Proof Suite — Ex-Command Lifecycle,
//! Config/TOML Resilience, and Non-Existent File Open Edge Cases.

use meow_core::{Buffer, KeyInput, Mode, Position};
use meow_engine::config::{load_workspace_config, resolve_config};
use meow_engine::session::EditorSession;
use meow_engine::workspace::Workspace;
use std::path::PathBuf;

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "meow-v101-{}-{}-{}",
        label,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_ex(session: &mut EditorSession, cmd: &str) {
    session.handle_key(KeyInput::Char(':'));
    for ch in cmd.chars() {
        session.handle_key(KeyInput::Char(ch));
    }
    session.handle_key(KeyInput::Enter);
}

#[test]
fn ex_command_write_write_as_quit_dirty_and_force_quit() {
    let dir = temp_dir("ex");
    let file_a = dir.join("a.rs");
    let file_b = dir.join("b.rs");
    std::fs::write(&file_a, "line1\nline2\nline3\n").unwrap();

    let mut ws = Workspace::new();
    ws.open_file(&file_a);
    ws.home_screen = false;
    let mut session = EditorSession::new(ws);

    // Edit buffer -> dirty.
    session.handle_key(KeyInput::Char('i'));
    session.handle_key(KeyInput::Char('X'));
    session.handle_key(KeyInput::Esc);
    assert!(session.workspace.active_buffer().unwrap().dirty);

    // `:q` on dirty buffer refuses rather than discarding unsaved work.
    run_ex(&mut session, "q");
    assert_eq!(session.workspace.buffers.len(), 1);
    assert!(session.workspace.active_buffer().unwrap().dirty);

    // `:w` writes to disk and clears dirty.
    run_ex(&mut session, "w");
    assert!(!session.workspace.active_buffer().unwrap().dirty);
    assert!(std::fs::read_to_string(&file_a).unwrap().starts_with('X'));

    // `:w <new_path>` writes to the new path.
    run_ex(&mut session, &format!("w {}", file_b.display()));
    assert!(file_b.exists());

    // `:<number>` jumps to 1-based line, clamped safely past EOF.
    run_ex(&mut session, "2");
    assert_eq!(
        session
            .workspace
            .active_buffer()
            .unwrap()
            .cursor_position()
            .line,
        1
    );
    run_ex(&mut session, "999");
    let buf = session.workspace.active_buffer().unwrap();
    assert!(buf.cursor_position().line < buf.line_count());

    // Unknown `:boguscmd` sets a clean status error message and never panics.
    run_ex(&mut session, "boguscmd");
    let msg = session.workspace.status_message.as_deref().unwrap_or("");
    assert!(
        msg.contains("Not an editor command"),
        "expected error status for :boguscmd, got: {msg:?}"
    );
    assert_eq!(session.vim.mode, Mode::Normal);

    // Edit again and `:q!` force-closes without losing control.
    session.handle_key(KeyInput::Char('i'));
    session.handle_key(KeyInput::Char('!'));
    session.handle_key(KeyInput::Esc);
    assert!(session.workspace.active_buffer().unwrap().dirty);
    run_ex(&mut session, "q!");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn malformed_and_partial_config_toml_falls_back_cleanly() {
    let dir = temp_dir("cfg");
    let meow_dir = dir.join(".meow");
    std::fs::create_dir_all(&meow_dir).unwrap();
    let cfg_path = meow_dir.join("config.toml");

    // Completely invalid TOML syntax must fall back to defaults without panicking.
    std::fs::write(&cfg_path, "this = [not valid toml {{{{").unwrap();
    let loaded = load_workspace_config(&dir);
    assert_eq!(
        loaded.theme.as_ref().and_then(|t| t.theme.as_deref()),
        Some("meow-corporate-dark")
    );

    // Partial TOML with unknown theme name & out-of-range numeric values parses cleanly.
    std::fs::write(
        &cfg_path,
        "[font]\nfont_size = 999.0\n[theme]\ntheme = \"does-not-exist\"\n",
    )
    .unwrap();
    let merged = resolve_config(&dir);
    assert_eq!(merged.font.as_ref().and_then(|f| f.font_size), Some(999.0));
    // Missing editor keys still retain built-in defaults.
    assert_eq!(merged.editor.as_ref().and_then(|e| e.tab_size), Some(4));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn open_nonexistent_file_creates_bound_buffer_and_saves() {
    let dir = temp_dir("newfile");
    let new_path = dir.join("brand_new.rs");
    assert!(!new_path.exists());

    let mut ws = Workspace::new();
    ws.open_file(&new_path);
    assert_eq!(ws.buffers.len(), 1);
    let buf = ws.active_buffer_mut().unwrap();
    assert_eq!(buf.path.as_deref(), Some(new_path.as_path()));
    assert!(!buf.dirty);

    buf.insert_str(Position::origin(), "fn created() {}\n");
    assert!(buf.dirty);
    buf.save().unwrap();
    assert!(!buf.dirty);
    assert_eq!(
        std::fs::read_to_string(&new_path).unwrap(),
        "fn created() {}\n"
    );

    // Also verify existing file open via Buffer::from_file works.
    let existing = Buffer::from_file(&new_path).unwrap();
    assert_eq!(existing.line_str(0).unwrap(), "fn created() {}");
    let _ = std::fs::remove_dir_all(&dir);
}
