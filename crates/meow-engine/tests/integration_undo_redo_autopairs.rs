//! Phase 2 integration test: Editing + Auto-Pairs + Undo/Redo + UTF-8.
//!
//! Verifies that typing with auto-pairs, then undoing and redoing repeatedly,
//! keeps buffer text, cursor bounds, and UTF-8 integrity 100% consistent (no
//! corrupted multi-byte sequences, no out-of-bounds cursor).
//!
//! Standard `#[test]` suite (no `#[gpui::test]`).

use meow_core::{Buffer, KeyInput, Mode, Position};
use meow_engine::session::EditorSession;
use meow_engine::workspace::Workspace;

fn insert_session(text: &str) -> EditorSession {
    let mut ws = Workspace::new();
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), text);
    buf.dirty = false;
    buf.saved_revision = buf.revision;
    buf.set_cursor_position(Position::origin());
    ws.buffers.push(buf);
    ws.active_buffer = 0;
    ws.home_screen = false;
    let mut session = EditorSession::new(ws);
    session.vim.mode = Mode::Insert;
    session
}

fn line(session: &EditorSession) -> String {
    session
        .workspace
        .active_buffer()
        .unwrap()
        .line_str(0)
        .unwrap_or_default()
}

fn buf_mut(session: &mut EditorSession) -> &mut Buffer {
    session.workspace.active_buffer_mut().unwrap()
}

/// Assert the cursor sits on a char boundary and line_str is sane (no raw
/// CR/LF). Repeated undo/redo must never corrupt multi-byte text.
fn assert_sane(session: &EditorSession) {
    let buf = session.workspace.active_buffer().unwrap();
    let text = buf.line_str(0).unwrap_or_default();
    assert!(!text.contains(['\n', '\r']));
    let cur = buf.cursor_position();
    assert!(cur.line < buf.line_count());
    let line_len = buf.line_len(cur.line).unwrap_or(0);
    assert!(
        cur.col <= line_len,
        "cursor {cur:?} beyond line len {line_len}"
    );
}

#[test]
fn typing_then_undo_redo_keeps_utf8_consistent() {
    // Build a multi-byte buffer char by char (exercises UTF-8 insert path).
    let mut session = insert_session("");
    type_chars(&mut session, "héllo wörld 日本語");
    assert_eq!(line(&session), "héllo wörld 日本語");
    assert_sane(&session);

    // Move to end, then type an opener: auto-pair closes at EOL.
    session.handle_key(KeyInput::End);
    type_chars(&mut session, "(");
    assert_eq!(
        line(&session),
        "héllo wörld 日本語()",
        "auto-pair closes at end of line"
    );
    assert_sane(&session);

    // Undo repeatedly back to the pre-pair text.
    let mut undos = 0;
    while line(&session) != "héllo wörld 日本語" && undos < 10 {
        buf_mut(&mut session).undo();
        undos += 1;
        assert_sane(&session);
    }
    assert_eq!(
        line(&session),
        "héllo wörld 日本語",
        "undo restores pre-pair text"
    );

    // Redo back to the paired text, then undo again — round-trip stability.
    let mut redos = 0;
    while line(&session) != "héllo wörld 日本語()" && redos < 20 {
        buf_mut(&mut session).redo();
        redos += 1;
        assert_sane(&session);
    }
    assert_eq!(
        line(&session),
        "héllo wörld 日本語()",
        "redo restores paired text"
    );

    buf_mut(&mut session).undo();
    assert_eq!(
        line(&session),
        "héllo wörld 日本語",
        "second undo restores pre-pair text"
    );
    assert_sane(&session);
}

fn type_chars(session: &mut EditorSession, chars: &str) {
    for ch in chars.chars() {
        session.handle_key(KeyInput::Char(ch));
    }
}
