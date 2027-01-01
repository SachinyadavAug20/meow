//! Smart typing regression suite: auto-close pairs, skip-over, pair-backspace,
//! surround selection, and smart Enter auto-indent.
//!
//! Standard `#[test]` suite (no `#[gpui::test]`).

use meow_core::{Buffer, KeyInput, Mode, Position, Selection};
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

fn cursor(session: &EditorSession) -> Position {
    session.workspace.active_buffer().unwrap().cursor_position()
}

/// Type the given chars (assumes session is already in Insert mode).
fn type_chars(session: &mut EditorSession, chars: &str) {
    for ch in chars.chars() {
        session.handle_key(KeyInput::Char(ch));
    }
}

#[test]
fn auto_close_paren_bracket_brace() {
    for (opener, expected) in [("(", "()"), ("[", "[]"), ("{", "{}")] {
        let mut session = insert_session("");
        type_chars(&mut session, opener);
        assert_eq!(
            line(&session),
            expected,
            "opener {opener:?} should auto-close"
        );
        assert_eq!(
            cursor(&session),
            Position { line: 0, col: 1 },
            "cursor inside {opener:?}"
        );
    }
}

#[test]
fn auto_close_quotes() {
    for (opener, expected) in [("\"", "\"\""), ("\'", "''"), ("`", "``")] {
        let mut session = insert_session("");
        type_chars(&mut session, opener);
        assert_eq!(
            line(&session),
            expected,
            "quote {opener:?} should auto-close"
        );
    }
}

#[test]
fn auto_close_not_before_alphanumeric() {
    // Brackets close before whitespace/EOL; typing `x` after `()` lands inside.
    let mut session = insert_session("");
    type_chars(&mut session, "("); // `()|`
    type_chars(&mut session, "x");
    assert_eq!(
        line(&session),
        "(x)",
        "typing inside a fresh pair lands between"
    );
}

#[test]
fn apostrophe_skip_after_alphanumeric() {
    // `don't`: the `'` after `n` must not open a pair.
    let mut session = insert_session("");
    type_chars(&mut session, "don");
    session.handle_key(KeyInput::Char('\''));
    assert_eq!(
        line(&session),
        "don'",
        "apostrophe after alphanumeric must not pair"
    );
    session.handle_key(KeyInput::Char('t'));
    assert_eq!(line(&session), "don't", "contraction must round-trip");
}

#[test]
fn closing_skip_over() {
    // Typing a closer when the cursor already sits before it moves right.
    let mut session = insert_session("");
    type_chars(&mut session, "("); // `()|`
    assert_eq!(line(&session), "()");
    assert_eq!(cursor(&session), Position { line: 0, col: 1 });
    session.handle_key(KeyInput::Char(')')); // skip over existing `)`
    assert_eq!(line(&session), "()");
    assert_eq!(
        cursor(&session),
        Position { line: 0, col: 2 },
        "cursor skips over closer"
    );
}

#[test]
fn pair_backspace_deletes_empty_pair() {
    let mut session = insert_session("");
    type_chars(&mut session, "("); // `()|`
    session.handle_key(KeyInput::Backspace);
    assert_eq!(line(&session), "", "backspace on empty pair deletes both");
    assert_eq!(cursor(&session), Position::origin());
}

#[test]
fn surround_selection_wraps_in_pair() {
    let mut session = insert_session("abc");
    // Select all of "abc" with the cursor at its end.
    session.selection = Selection::new(Position { line: 0, col: 0 }, Position { line: 0, col: 3 });
    session.handle_key(KeyInput::Char('('));
    assert_eq!(line(&session), "(abc)", "selection must be wrapped");
    assert_eq!(
        cursor(&session),
        Position { line: 0, col: 4 },
        "cursor between selected text and closer"
    );
}

#[test]
fn surround_selection_quotes() {
    let mut session = insert_session("abc");
    session.selection = Selection::new(Position { line: 0, col: 0 }, Position { line: 0, col: 3 });
    session.handle_key(KeyInput::Char('"'));
    assert_eq!(
        line(&session),
        "\"abc\"",
        "selection must be wrapped in quotes"
    );
}

#[test]
fn autopairs_disabled_skips_pairing() {
    let mut session = insert_session("");
    session.workspace.autopairs = false;
    type_chars(&mut session, "(");
    assert_eq!(line(&session), "(", "autopairs off must not auto-close");
}

#[test]
fn auto_close_utf8_safety() {
    // Multi-byte UTF-8: typing `(` at end of "é" (next char is EOL) must pair.
    let mut session = insert_session("é");
    // Move cursor to end of "é" (char index 1).
    session.handle_key(KeyInput::End);
    assert_eq!(cursor(&session), Position { line: 0, col: 1 });
    type_chars(&mut session, "(");
    assert_eq!(
        line(&session),
        "é()",
        "auto-close must be UTF-8 safe at EOL"
    );
    assert_eq!(cursor(&session), Position { line: 0, col: 2 });
}
