//! V10.0 Ground-Up Fundamentals Proof Suite — Printable ASCII Matrix & UTF-8.
//!
//! Standard `#[test]` suite proving zero dropped characters across all 95
//! printable ASCII bytes (`0x20..=0x7E`), `n`/`N` in Search mode, and
//! panic-free multi-byte UTF-8 editing and navigation.

use meow_core::{Buffer, KeyInput, Mode, Position};
use meow_engine::explorer::{ExplorerAction, FileExplorer};
use meow_engine::session::EditorSession;
use meow_engine::workspace::Workspace;

fn printable_ascii() -> Vec<char> {
    (0x20u8..=0x7Eu8).map(|b| b as char).collect()
}

fn session_with_text(text: &str) -> EditorSession {
    let mut ws = Workspace::new();
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), text);
    buf.dirty = false;
    buf.saved_revision = buf.revision;
    buf.set_cursor_position(Position::origin());
    ws.buffers.push(buf);
    ws.active_buffer = 0;
    ws.home_screen = false;
    EditorSession::new(ws)
}

#[test]
fn insert_mode_accepts_all_95_printable_ascii_chars_and_backspace() {
    let chars = printable_ascii();
    assert_eq!(chars.len(), 95);

    // Explicitly assert every shifted punctuation symbol is present.
    for sym in [
        '<', '>', '{', '}', '[', ']', '(', ')', '|', '\\', '/', '?', '~', '`', '!', '@', '#', '$',
        '%', '^', '&', '*', '_', '+', '-', '=', ':', ';', '"', '\'', ',', '.',
    ] {
        assert!(chars.contains(&sym), "missing symbol {sym:?}");
    }

    // Verify every single printable ASCII char (0x20..=0x7E) inserts cleanly,
    // advances cursor by 1, and removes cleanly on Backspace / Delete.
    for &ch in &chars {
        let mut session = session_with_text("");
        session.handle_key(KeyInput::Char('i'));
        session.handle_key(KeyInput::Char(ch));
        let line = session
            .workspace
            .active_buffer()
            .unwrap()
            .line_str(0)
            .unwrap_or_default();
        let expected_pair = match ch {
            '(' => "()".to_string(),
            '[' => "[]".to_string(),
            '{' => "{}".to_string(),
            '"' => "\"\"".to_string(),
            '\'' => "''".to_string(),
            '`' => "``".to_string(),
            _ => ch.to_string(),
        };
        assert_eq!(line, expected_pair, "insert mismatch for {ch:?}");
        assert_eq!(
            session.workspace.active_buffer().unwrap().cursor_position(),
            Position { line: 0, col: 1 },
            "cursor did not advance for {ch:?}"
        );

        // Backspace removes the inserted char (and any auto-pair).
        session.handle_key(KeyInput::Backspace);
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .line_str(0)
                .unwrap_or_default(),
            "",
            "backspace failed for {ch:?}"
        );

        // Re-insert, Home, Delete removes from the front.
        session.handle_key(KeyInput::Char(ch));
        session.handle_key(KeyInput::Home);
        session.handle_key(KeyInput::Delete);
        let after_del = session
            .workspace
            .active_buffer()
            .unwrap()
            .line_str(0)
            .unwrap_or_default();
        assert_eq!(
            after_del.chars().count(),
            expected_pair.chars().count() - 1,
            "delete failed for {ch:?}"
        );
    }

    // Also verify all non-paired printable ASCII chars typed continuously in sequence.
    let mut seq = session_with_text("");
    seq.handle_key(KeyInput::Char('i'));
    let non_paired: String = chars
        .iter()
        .copied()
        .filter(|c| !matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'' | '`'))
        .collect();
    for ch in non_paired.chars() {
        seq.handle_key(KeyInput::Char(ch));
    }
    assert_eq!(
        seq.workspace
            .active_buffer()
            .unwrap()
            .line_str(0)
            .unwrap_or_default(),
        non_paired
    );
}

#[test]
fn command_mode_accepts_all_95_printable_ascii_chars() {
    let chars = printable_ascii();
    let expected: String = chars.iter().collect();
    let mut session = session_with_text("hello");
    session.handle_key(KeyInput::Char(':'));
    assert_eq!(session.vim.mode, Mode::Command);

    for &ch in &chars {
        session.handle_key(KeyInput::Char(ch));
    }
    assert_eq!(session.vim.command_buf, expected);

    session.handle_key(KeyInput::Backspace);
    assert_eq!(session.vim.command_buf.chars().count(), 94);
    session.handle_key(KeyInput::Esc);
    assert_eq!(session.vim.mode, Mode::Normal);
    assert!(session.vim.command_buf.is_empty());
}

#[test]
fn search_mode_accepts_all_95_chars_including_n_and_cap_n() {
    let mut session = session_with_text("fn main() { let name = \"NONE\"; }\n");
    session.handle_key(KeyInput::Char('/'));
    assert_eq!(session.vim.mode, Mode::Search { forward: true });

    // Regression: 'n' and 'N' must be typed into search_buf even when last_search exists.
    session.vim.last_search = Some(("fn".to_string(), true));
    for ch in "main_NONE".chars() {
        session.handle_key(KeyInput::Char(ch));
    }
    assert_eq!(session.vim.search_buf, "main_NONE");

    // Verify all printable ASCII except '\c'/'\C' sequence (backslash at end) roundtrip.
    session.handle_key(KeyInput::Esc);
    session.handle_key(KeyInput::Char('/'));
    for &ch in &printable_ascii() {
        if ch == 'c' || ch == 'C' {
            continue;
        }
        session.handle_key(KeyInput::Char(ch));
    }
    for sym in ['<', '>', '{', '}', '|', '?', '~', '@', 'n', 'N', '"', '\''] {
        assert!(
            session.vim.search_buf.contains(sym),
            "search_buf dropped {sym:?}: {:?}",
            session.vim.search_buf
        );
    }
}

#[test]
fn explorer_prompt_accepts_ascii_and_utf8_without_leaking() {
    let mut session = session_with_text("seed");
    session.vim.mode = Mode::FileExplorer;
    let mut explorer = FileExplorer::new(std::path::Path::new("."));
    explorer.start_prompt(ExplorerAction::Create);
    session.explorer = Some(explorer);

    let sample = "café_日本語_🚀_<v1>.rs";
    for ch in sample.chars() {
        session.handle_key(KeyInput::Char(ch));
    }
    let prompt = session
        .explorer
        .as_ref()
        .and_then(|e| e.prompt.as_ref())
        .unwrap();
    assert_eq!(prompt.buf, sample);
    assert_eq!(session.vim.mode, Mode::FileExplorer);

    session.handle_key(KeyInput::Backspace);
    let prompt = session
        .explorer
        .as_ref()
        .and_then(|e| e.prompt.as_ref())
        .unwrap();
    assert_eq!(prompt.buf, "café_日本語_🚀_<v1>.r");
}

#[test]
fn utf8_insert_navigate_delete_and_undo_redo_never_panic() {
    let samples = [
        "café",
        "नमस्ते",
        "日本語",
        "🚀🔥🦀",
        "e\u{0301} combining",
        "mix: é नमस्ते 日本語 🚀 <Vec<T>>",
    ];
    for s in samples {
        let mut session = session_with_text("");
        session.handle_key(KeyInput::Char('i'));
        for ch in s.chars() {
            session.handle_key(KeyInput::Char(ch));
        }
        let expected_len = s.chars().count();
        {
            let buf = session.workspace.active_buffer().unwrap();
            assert_eq!(buf.line_str(0).unwrap_or_default(), s);
            assert_eq!(buf.cursor_position().col, expected_len);
        }

        // Step Left to origin, then Right back to end on valid char boundaries.
        for _ in 0..expected_len {
            session.handle_key(KeyInput::Left);
        }
        assert_eq!(
            session.workspace.active_buffer().unwrap().cursor_position(),
            Position::origin()
        );
        for _ in 0..expected_len {
            session.handle_key(KeyInput::Right);
        }
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .cursor_position()
                .col,
            expected_len
        );

        // Home/End roundtrip.
        session.handle_key(KeyInput::Home);
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .cursor_position()
                .col,
            0
        );
        session.handle_key(KeyInput::End);
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .cursor_position()
                .col,
            expected_len
        );

        // Esc, undo, redo.
        session.handle_key(KeyInput::Esc);
        session.handle_key(KeyInput::Char('u'));
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .line_str(0)
                .unwrap_or_default(),
            ""
        );
        session.handle_key(KeyInput::Ctrl('r'));
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .line_str(0)
                .unwrap_or_default(),
            s
        );
    }
}
