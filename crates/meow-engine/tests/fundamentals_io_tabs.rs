//! V10.0 Ground-Up Fundamentals Proof Suite — File I/O, Edge Cases, Undo/Redo, Tabs & Split.

use meow_core::{Buffer, BufferKind, KeyInput, Mode, Position};
use meow_engine::session::EditorSession;
use meow_engine::workspace::Workspace;
use std::path::PathBuf;

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "meow-fund-{}-{}-{}",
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

#[test]
fn file_roundtrip_preserves_lf_crlf_empty_and_no_trailing_newline() {
    let dir = temp_dir("eol");
    for (name, content) in [
        ("lf.txt", "line1\nline2\nline3\n"),
        ("crlf.txt", "line1\r\nline2\r\nline3\r\n"),
        ("empty.txt", ""),
        ("no_nl.txt", "only one line"),
    ] {
        let p = dir.join(name);
        std::fs::write(&p, content).unwrap();
        let mut buf = Buffer::from_file(&p).unwrap();
        assert_eq!(buf.kind, BufferKind::Text);
        assert_eq!(buf.rope.to_string(), content, "read mismatch for {name}");
        assert!(!buf.dirty);

        // Save without losing line endings or trailing newline state.
        buf.save().unwrap();
        assert!(!buf.dirty);
        assert_eq!(
            std::fs::read_to_string(&p).unwrap(),
            content,
            "save mismatch for {name}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dirty_flag_sets_on_edit_and_clears_on_undo_and_save() {
    let dir = temp_dir("dirty");
    let p = dir.join("sample.rs");
    std::fs::write(&p, "fn main() {}\n").unwrap();

    let mut buf = Buffer::from_file(&p).unwrap();
    assert!(!buf.dirty);

    buf.insert_char(Position { line: 0, col: 0 }, 'x');
    assert!(buf.dirty);

    buf.undo();
    assert!(!buf.dirty, "undo back to saved revision must clear dirty");

    buf.redo();
    assert!(buf.dirty);

    buf.save().unwrap();
    assert!(!buf.dirty);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn atomic_save_failure_preserves_dirty_and_leaves_no_temp_file() {
    let dir = temp_dir("unwritable");
    let target_is_dir = dir.join("actually_a_dir");
    std::fs::create_dir_all(&target_is_dir).unwrap();

    let mut buf = Buffer::empty();
    buf.path = Some(target_is_dir.clone());
    buf.insert_str(Position::origin(), "important unsaved content");
    assert!(buf.dirty);

    let err = buf.save();
    assert!(err.is_err(), "saving over a directory must return Err");
    assert!(buf.dirty, "failed save must keep buffer dirty");

    // Ensure no orphaned `.meow-tmp-*` files remain.
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(".meow-tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "orphaned temp files: {leftovers:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn binary_nul_and_invalid_utf8_demote_to_binary_preview() {
    let dir = temp_dir("binary");
    let nul_file = dir.join("has_nul.txt");
    std::fs::write(&nul_file, b"hello\0world").unwrap();
    let buf_nul = Buffer::from_file(&nul_file).unwrap();
    assert_eq!(buf_nul.kind, BufferKind::Binary);

    let bad_utf8 = dir.join("bad_utf8.txt");
    std::fs::write(&bad_utf8, [0xFF, 0xFE, 0xFD, b'a']).unwrap();
    let buf_bad = Buffer::from_file(&bad_utf8).unwrap();
    assert_eq!(buf_bad.kind, BufferKind::Binary);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn long_single_line_and_50k_line_file_safety() {
    let dir = temp_dir("scale");

    // 10,000-character single line.
    let long_line = "a".repeat(10_000);
    let p_long = dir.join("long.txt");
    std::fs::write(&p_long, &long_line).unwrap();
    let buf_long = Buffer::from_file(&p_long).unwrap();
    assert_eq!(buf_long.line_count(), 1);
    assert_eq!(buf_long.line_len(0), Some(10_000));
    assert!(!buf_long.line_str(0).unwrap().contains('\n'));

    // 50,000-line file open & cursor clamp.
    let big: String = (0..50_000).map(|i| format!("line {i}\n")).collect();
    let p_big = dir.join("big.txt");
    std::fs::write(&p_big, &big).unwrap();
    let mut buf_big = Buffer::from_file(&p_big).unwrap();
    assert!(buf_big.line_count() >= 50_000);
    buf_big.set_cursor_position(Position {
        line: 49_999,
        col: 99,
    });
    assert!(buf_big.cursor_position().line < buf_big.line_count());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn undo_redo_compound_branch_stress_maintains_bounds() {
    let mut ws = Workspace::new();
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "alpha\nbeta\ngamma\n");
    buf.undo_stack = Default::default();
    buf.redo_stack = Default::default();
    buf.dirty = false;
    buf.saved_revision = buf.revision;
    buf.set_cursor_position(Position::origin());
    ws.buffers.push(buf);
    ws.active_buffer = 0;
    ws.home_screen = false;
    let mut session = EditorSession::new(ws);

    // Edit 1: insert prefix in Insert mode.
    session.handle_key(KeyInput::Char('i'));
    for ch in "one_".chars() {
        session.handle_key(KeyInput::Char(ch));
    }
    session.handle_key(KeyInput::Esc);
    assert_eq!(session.vim.mode, Mode::Normal);

    // Edit 2: move down and delete line.
    session.handle_key(KeyInput::Char('j'));
    session.handle_key(KeyInput::Char('d'));
    session.handle_key(KeyInput::Char('d'));

    let after_edits = session.workspace.active_buffer().unwrap().rope.to_string();

    // Undo all back to original clean state.
    while session
        .workspace
        .active_buffer_mut()
        .unwrap()
        .undo()
        .is_some()
    {
        let b = session.workspace.active_buffer().unwrap();
        assert!(b.cursor_position().line < b.line_count().max(1));
    }
    assert_eq!(
        session.workspace.active_buffer().unwrap().rope.to_string(),
        "alpha\nbeta\ngamma\n"
    );

    // Redo all back to after_edits.
    while session
        .workspace
        .active_buffer_mut()
        .unwrap()
        .redo()
        .is_some()
    {
        let b = session.workspace.active_buffer().unwrap();
        assert!(b.cursor_position().line < b.line_count().max(1));
    }
    assert_eq!(
        session.workspace.active_buffer().unwrap().rope.to_string(),
        after_edits
    );

    // Undo once and branch-edit; redo stack must be cleared.
    session.handle_key(KeyInput::Char('u'));
    session.handle_key(KeyInput::Char('i'));
    session.handle_key(KeyInput::Char('Z'));
    session.handle_key(KeyInput::Esc);
    assert!(
        session
            .workspace
            .active_buffer_mut()
            .unwrap()
            .redo()
            .is_none()
    );
}

#[test]
fn tab_lifecycle_and_reopen_closed_tab() {
    let dir = temp_dir("tabs");
    let a = dir.join("a.rs");
    let b = dir.join("b.rs");
    std::fs::write(&a, "fn a() {}\n").unwrap();
    std::fs::write(&b, "fn b() {}\n").unwrap();

    let mut ws = Workspace::new();
    ws.open_file(&a);
    ws.open_file(&b);
    assert_eq!(ws.buffers.len(), 2);
    assert_eq!(ws.active_buffer, 1);

    // Switch to tab 0, verify shared mutation visibility (split panes read same buffer index).
    ws.active_buffer = 0;
    ws.buffers[0].insert_char(Position::origin(), '!');
    assert!(ws.buffers[0].rope.to_string().starts_with("!fn a()"));

    // Close clean tab 1 and reopen it via reopen_closed_tab.
    ws.active_buffer = 1;
    ws.closed_tabs.push((b.clone(), 0, 0));
    ws.buffers.remove(1);
    ws.active_buffer = 0;
    assert_eq!(ws.buffers.len(), 1);

    assert!(ws.reopen_closed_tab());
    assert_eq!(ws.buffers.len(), 2);
    assert_eq!(
        ws.active_buffer().and_then(|buf| buf.path.as_ref()),
        Some(&b)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
