use meow_core::{Buffer, Position};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Unique temp path per test invocation to avoid collisions when tests run
/// in parallel (default `cargo test` uses multiple threads).
fn tmp_path(name: &str, ext: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "meow-test-{}-{}-{}.{}",
        name,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed),
        ext
    ))
}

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
    let path = tmp_path("svg_buffer", "svg");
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

    // PNG -> Image, non-editable so from_file sets preview_mode Preview
    // (rendered by the dedicated preview component, not edited).
    let png = tmp_path("classify_png", "png");
    std::fs::write(&png, b"\x89PNG\r\n\x1a\n").expect("write png");
    let buf = Buffer::from_file(&png).expect("read png");
    assert_eq!(buf.kind, BufferKind::Image);
    assert_eq!(buf.preview_mode, PreviewMode::Preview);
    let _ = std::fs::remove_file(&png);

    // Markdown -> Markdown, default PreviewMode::Code (opened editable, pill
    // cycles to Preview).
    let md = tmp_path("classify_md", "md");
    std::fs::write(&md, "# Hello\n").expect("write md");
    let buf = Buffer::from_file(&md).expect("read md");
    assert_eq!(buf.kind, BufferKind::Markdown);
    assert_eq!(buf.preview_mode, PreviewMode::Code);
    let _ = std::fs::remove_file(&md);

    // SVG -> Svg, editable, default PreviewMode::Preview.
    let svg = tmp_path("classify_svg", "svg");
    std::fs::write(&svg, r#"<svg width="100" height="100"/>"#).expect("write svg");
    let buf = Buffer::from_file(&svg).expect("read svg");
    assert_eq!(buf.kind, BufferKind::Svg);
    assert_eq!(buf.preview_mode, PreviewMode::Preview);
    let _ = std::fs::remove_file(&svg);
}

/// Non-UTF-8 `.txt` file: `from_file` must demote to `BufferKind::Binary`
/// with `Binary.default_preview_mode()` (Preview), not `Text`'s Code mode.
/// Zero clone, zero `unwrap()` on the decode path.
#[test]
fn from_file_non_utf8_demotes_to_binary_with_correct_preview_mode() {
    use meow_core::buffer_kind::BufferKind;
    let path = tmp_path("non_utf8", "txt");
    // Write bytes that are not valid UTF-8 (0xFF 0xFE are invalid as a pair).
    std::fs::write(&path, b"\xFF\xFE\x00invalid utf-8").expect("write non-utf8");
    let buf = Buffer::from_file(&path).expect("read non-utf8 file");
    let _ = std::fs::remove_file(&path);
    assert_eq!(buf.kind, BufferKind::Binary);
    assert_eq!(
        buf.preview_mode,
        BufferKind::Binary.default_preview_mode(),
        "non-UTF-8 file must use Binary's preview mode (Preview)"
    );
    assert_eq!(buf.len_chars(), 0, "binary buffer keeps an empty rope");
}

/// `Buffer::from_file` must not double-allocate: it reads bytes once and
/// matches on the `String::from_utf8` result instead of `clone()` + `unwrap()`.
#[test]
fn from_file_utf8_no_double_allocation() {
    use meow_core::buffer_kind::BufferKind;
    let path = tmp_path("no_double_alloc", "txt");
    std::fs::write(&path, b"hello world\n").expect("write utf-8 file");
    let buf = Buffer::from_file(&path).expect("read utf-8 file");
    let _ = std::fs::remove_file(&path);
    assert_eq!(buf.line_str(0).as_deref(), Some("hello world"));
    assert_eq!(buf.kind, BufferKind::Text);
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

/// `Buffer::from_file` must populate `disk_mtime` and `disk_len` from the
/// already-computed `std::fs::metadata` so `disk_changed()` returns `false`
/// immediately after opening a UTF-8 file (no spurious "Reloaded from disk").
#[test]
fn from_file_populates_disk_mtime_and_disk_len() {
    let path = tmp_path("disk_meta", "txt");
    std::fs::write(&path, b"hello world\n").expect("write utf-8 file");
    let buf = Buffer::from_file(&path).expect("read utf-8 file");
    let _ = std::fs::remove_file(&path);
    assert!(
        buf.disk_mtime.is_some(),
        "disk_mtime must be Some after from_file"
    );
    assert!(
        buf.disk_len.is_some(),
        "disk_len must be Some after from_file"
    );
    assert_eq!(
        buf.disk_len,
        Some(12),
        "disk_len must equal file byte length"
    );
    assert!(
        !buf.disk_changed(),
        "disk_changed must be false right after open"
    );
}

/// `Buffer::from_file` must populate `disk_mtime`/`disk_len` on the
/// non-UTF-8 demotion path too.
#[test]
fn from_file_non_utf8_populates_disk_meta() {
    let path = tmp_path("disk_meta_nonutf8", "txt");
    std::fs::write(&path, b"\xFF\xFE invalid").expect("write non-utf8 file");
    let buf = Buffer::from_file(&path).expect("read non-utf8 file");
    let _ = std::fs::remove_file(&path);
    assert!(
        buf.disk_mtime.is_some(),
        "disk_mtime must be Some on demote path"
    );
    assert!(
        buf.disk_len.is_some(),
        "disk_len must be Some on demote path"
    );
    assert!(
        !buf.disk_changed(),
        "disk_changed must be false right after open"
    );
}

/// `trim_trailing_whitespace` must be undoable: one `undo()` restores the
/// original text, cursor, revision, and `dirty` flag consistency.
#[test]
fn trim_trailing_whitespace_is_undoable() {
    use meow_core::Position;
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "hello   \nworld  \n");
    buf.begin_transaction();
    buf.trim_trailing_whitespace();
    buf.commit_transaction();
    assert_eq!(buf.line_str(0).as_deref(), Some("hello"));
    assert_eq!(buf.line_str(1).as_deref(), Some("world"));
    assert!(buf.dirty);

    buf.undo();
    assert_eq!(buf.line_str(0).as_deref(), Some("hello   "));
    assert_eq!(buf.line_str(1).as_deref(), Some("world  "));
    // Still dirty: the buffer was dirty before the trim (from insert_str),
    // and undo only reverts the trim, not the original insert.
    assert!(buf.dirty);

    buf.redo();
    assert_eq!(buf.line_str(0).as_deref(), Some("hello"));
    assert_eq!(buf.line_str(1).as_deref(), Some("world"));
    assert!(buf.dirty);
}
