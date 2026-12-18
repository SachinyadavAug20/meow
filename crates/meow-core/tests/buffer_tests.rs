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

#[test]
fn svg_buffer_loads_xml_source_and_is_editable() {
    use meow_core::buffer_kind::BufferKind;
    let dir = std::env::temp_dir();
    let path = dir.join(format!("meow_test_svg_{}.svg", std::process::id()));
    std::fs::write(
        &path,
        r#"<svg width="100" height="100"><circle cx="50" cy="50" r="40"/></svg>"#,
    )
    .expect("write svg");
    let buf = Buffer::from_file(&path).expect("read svg");
    let _ = std::fs::remove_file(&path);
    assert_eq!(buf.kind, BufferKind::Svg);
    assert!(BufferKind::Svg.is_editable());
    assert!(
        buf.len_chars() > 0,
        "SVG XML source should be loaded into the rope"
    );
    assert_eq!(
        buf.line_str(0).as_deref(),
        Some(r#"<svg width="100" height="100"><circle cx="50" cy="50" r="40"/></svg>"#)
    );
}

/// `Buffer::from_file` must classify images/SVG/Markdown by extension with the
/// correct `BufferKind` and default `PreviewMode`, and must never panic on any
/// of them.
#[test]
fn from_file_classifies_kind_and_preview_mode() {
    use meow_core::buffer_kind::{BufferKind, PreviewMode};
    let dir = std::env::temp_dir();

    // PNG -> Image, non-editable so from_file sets preview_mode Preview
    // (rendered by the dedicated preview component, not edited).
    let png = dir.join(format!("meow_test_{}.png", std::process::id()));
    std::fs::write(&png, b"\x89PNG\r\n\x1a\n").expect("write png");
    let buf = Buffer::from_file(&png).expect("read png");
    assert_eq!(buf.kind, BufferKind::Image);
    assert_eq!(buf.preview_mode, PreviewMode::Preview);
    let _ = std::fs::remove_file(&png);

    // Markdown -> Markdown, default PreviewMode::Code (opened editable, pill
    // cycles to Preview).
    let md = dir.join(format!("meow_test_{}.md", std::process::id()));
    std::fs::write(&md, "# Hello\n").expect("write md");
    let buf = Buffer::from_file(&md).expect("read md");
    assert_eq!(buf.kind, BufferKind::Markdown);
    assert_eq!(buf.preview_mode, PreviewMode::Code);
    let _ = std::fs::remove_file(&md);

    // SVG -> Svg, editable, default PreviewMode::Preview.
    let svg = dir.join(format!("meow_test_{}.svg", std::process::id()));
    std::fs::write(&svg, r#"<svg width="100" height="100"/>"#).expect("write svg");
    let buf = Buffer::from_file(&svg).expect("read svg");
    assert_eq!(buf.kind, BufferKind::Svg);
    assert_eq!(buf.preview_mode, PreviewMode::Preview);
    let _ = std::fs::remove_file(&svg);
}

/// Multiple inserts within one transaction group into a single undo step:
/// one `undo()` reverts the whole group.
#[test]
fn transaction_groups_multiple_inserts() {
    let mut buf = Buffer::empty();
    buf.begin_transaction();
    buf.insert_str(Position::origin(), "hello");
    buf.insert_str(Position { line: 0, col: 5 }, " world");
    buf.commit_transaction();

    // One undo entry exists.
    assert_eq!(buf.line_str(0).as_deref(), Some("hello world"));

    buf.undo();
    assert_eq!(buf.line_str(0).as_deref(), Some(""));
    assert_eq!(buf.cursor_position(), Position::origin());

    buf.redo();
    assert_eq!(buf.line_str(0).as_deref(), Some("hello world"));
    assert_eq!(buf.cursor_position(), Position { line: 0, col: 11 });
}

/// Insert followed by backspace (delete) within one transaction must not
/// corrupt the buffer on undo — the classic Neovim undo bug.
#[test]
fn insert_then_backspace_no_corruption() {
    let mut buf = Buffer::empty();
    buf.begin_transaction();
    buf.insert_str(Position::origin(), "abc"); // "abc"
    buf.delete_range(2, 3); // "ab"  (remove 'c')
    buf.insert_str(Position { line: 0, col: 2 }, "d"); // "abd"
    buf.commit_transaction();

    assert_eq!(buf.line_str(0).as_deref(), Some("abd"));

    // One `undo` restores the exact original empty buffer (no corruption).
    buf.undo();
    assert_eq!(buf.line_str(0).as_deref(), Some(""));
    assert_eq!(buf.cursor_position(), Position::origin());

    buf.redo();
    assert_eq!(buf.line_str(0).as_deref(), Some("abd"));
}

/// An insert session with no edits pushes zero undo entries (`i` then `Esc`).
#[test]
fn empty_insert_session_no_undo_entry() {
    let mut buf = Buffer::empty();
    buf.begin_transaction();
    // No edits recorded.
    buf.commit_transaction();

    assert!(buf.undo().is_none());
    assert!(buf.redo().is_none());
    assert_eq!(buf.line_str(0).as_deref(), Some(""));
}

/// Undoing back to the saved revision clears `dirty`.
#[test]
fn dirty_cleared_on_undo_to_saved_state() {
    let mut buf = Buffer::empty();
    buf.saved_revision = buf.revision; // simulate a successful save
    assert!(!buf.dirty);

    buf.begin_transaction();
    buf.insert_str(Position::origin(), "hello");
    buf.commit_transaction();
    assert!(buf.dirty);

    // Undo back to saved revision.
    buf.undo();
    assert!(!buf.dirty);
    assert_eq!(buf.line_str(0).as_deref(), Some(""));
}
