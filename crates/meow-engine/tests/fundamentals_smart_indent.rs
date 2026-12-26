//! V12.0 Regression Tests — Smart Indentation & Auto-Pairs across languages.

use meow_core::{Buffer, KeyInput, Language, Position};
use meow_engine::session::EditorSession;
use meow_engine::workspace::Workspace;

fn session_for_lang(lang: Language, text: &str) -> EditorSession {
    let mut ws = Workspace::new();
    let mut buf = Buffer::empty();
    buf.language = lang;
    if !text.is_empty() {
        buf.insert_str(Position::origin(), text);
    }
    buf.dirty = false;
    buf.saved_revision = buf.revision;
    ws.buffers.push(buf);
    ws.active_buffer = 0;
    ws.home_screen = false;
    EditorSession::new(ws)
}

#[test]
fn brace_enter_expands_three_lines_preserving_base_indent() {
    for (lang, indent_unit) in [
        (Language::Rust, "    "),
        (Language::TypeScript, "  "),
        (Language::Go, "\t"),
        (Language::Cpp, "    "),
    ] {
        let mut s = session_for_lang(lang, "    fn demo() ");
        s.handle_key(KeyInput::Char('A'));
        s.handle_key(KeyInput::Char('{'));
        s.handle_key(KeyInput::Enter);

        let b = s.workspace.active_buffer().unwrap();
        assert_eq!(b.line_str(0).unwrap(), "    fn demo() {", "{lang:?}");
        assert_eq!(
            b.line_str(1).unwrap(),
            format!("    {indent_unit}"),
            "{lang:?} middle indent mismatch"
        );
        assert_eq!(
            b.line_str(2).unwrap(),
            "    }",
            "{lang:?} closing brace alignment mismatch"
        );
        assert_eq!(
            b.cursor_position(),
            Position {
                line: 1,
                col: 4 + indent_unit.chars().count()
            },
            "{lang:?} cursor mismatch"
        );
    }
}

#[test]
fn python_colon_enter_indents_four_spaces_on_line_zero() {
    let mut s = session_for_lang(Language::Python, "");
    s.handle_key(KeyInput::Char('i'));
    for ch in "def greet(name):".chars() {
        s.handle_key(KeyInput::Char(ch));
    }
    s.handle_key(KeyInput::Enter);
    let b = s.workspace.active_buffer().unwrap();
    assert_eq!(b.line_str(0).unwrap(), "def greet(name):");
    assert_eq!(b.line_str(1).unwrap(), "    ");
    assert_eq!(b.cursor_position(), Position { line: 1, col: 4 });
}

#[test]
fn autopair_inserts_and_overtypes_closing_delimiters() {
    for (open, close) in [('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')] {
        let mut s = session_for_lang(Language::Rust, "");
        s.handle_key(KeyInput::Char('i'));
        s.handle_key(KeyInput::Char(open));
        assert_eq!(
            s.workspace.active_buffer().unwrap().line_str(0).unwrap(),
            format!("{open}{close}"),
            "failed to auto-pair {open}"
        );
        s.handle_key(KeyInput::Char(close));
        assert_eq!(
            s.workspace.active_buffer().unwrap().line_str(0).unwrap(),
            format!("{open}{close}"),
            "failed to overtype closing {close}"
        );
        assert_eq!(
            s.workspace.active_buffer().unwrap().cursor_position().col,
            2
        );
    }
}
