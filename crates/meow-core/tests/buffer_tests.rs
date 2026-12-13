use meow_core::{Buffer, Position};

#[test]
fn line_str_never_contains_line_endings() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let path = std::path::Path::new(manifest_dir).join("../../Cargo.toml");
    let buffer = Buffer::from_file(&path).expect("failed to read Cargo.toml");
    assert!(
        buffer.line_count() > 1,
        "Cargo.toml should be a multi-line file"
    );
    for line in 0..buffer.line_count() {
        let s = buffer.line_str(line).expect("line should exist");
        assert!(
            !s.contains('\n'),
            "line {line} should not contain newline: {:?}",
            s
        );
        assert!(
            !s.contains('\r'),
            "line {line} should not contain carriage return: {:?}",
            s
        );
    }
}

#[test]
fn undo_redo_roundtrip() {
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "hello");
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 5 });
    buf.insert_str(Position { line: 0, col: 5 }, " world");
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 11 });
    assert_eq!(buf.line_str(0).as_deref(), Some("hello world"));

    buf.undo();
    assert_eq!(buf.line_str(0).as_deref(), Some("hello"));
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 5 });

    buf.redo();
    assert_eq!(buf.line_str(0).as_deref(), Some("hello world"));
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 11 });
}

#[test]
fn set_cursor_clamps_to_bounds() {
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "abc");
    buf.set_cursor_position(Position { line: 0, col: 100 });
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 3 });
    buf.set_cursor_position(Position { line: 100, col: 0 });
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 0 });
}

#[test]
fn text_between_returns_document_order() {
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "abcdef");
    assert_eq!(
        buf.text_between(Position { line: 0, col: 1 }, Position { line: 0, col: 4 }),
        "bcd"
    );
    assert_eq!(
        buf.text_between(Position { line: 0, col: 4 }, Position { line: 0, col: 1 }),
        "bcd"
    );
}
