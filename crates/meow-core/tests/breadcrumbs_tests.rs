//! Integration tests for [`crate::breadcrumbs`] (path segments and enclosing
//! symbol resolution).

use meow_core::Language;
use meow_core::breadcrumbs::{
    EnclosingSymbol, extract_symbol_slice, find_enclosing_symbol, path_segments,
};

#[test]
fn path_segments_splits_forward_slashes() {
    assert_eq!(
        path_segments("dir/subdir/file.rs"),
        vec!["dir", "subdir", "file.rs"]
    );
}

#[test]
fn path_segments_handles_backslashes() {
    assert_eq!(
        path_segments("dir\\subdir\\file.rs"),
        vec!["dir", "subdir", "file.rs"]
    );
}

#[test]
fn path_segments_drops_empty_segments() {
    assert_eq!(path_segments("/dir//file.rs/"), vec!["dir", "file.rs"]);
    assert_eq!(path_segments("file.rs"), vec!["file.rs"]);
    assert!(path_segments("").is_empty());
}

#[test]
fn find_enclosing_symbol_rust_fn() {
    let text = "fn foo() {\n    let x = 1;\n}\nfn bar() {\n    let y = 2;\n}\n";
    let sym = find_enclosing_symbol(text, Language::Rust, 1).unwrap();
    assert_eq!(sym.name, "foo");
    assert_eq!(sym.kind, "fn");
    assert_eq!(sym.start_line, 0);
    assert_eq!(sym.end_line, 2);
}

#[test]
fn find_enclosing_symbol_rust_impl() {
    let text = "impl Foo {\n    fn method(&self) {}\n}\n";
    // Cursor on the `impl Foo` declaration line itself.
    let sym = find_enclosing_symbol(text, Language::Rust, 0).unwrap();
    assert_eq!(sym.name, "Foo");
    assert_eq!(sym.kind, "impl");
    assert_eq!(sym.start_line, 0);
    assert_eq!(sym.end_line, 2);
}

#[test]
fn find_enclosing_symbol_cursor_outside_symbol() {
    let text = "fn foo() {\n    let x = 1;\n}\n\nlet z = 3;\n";
    // Line 4 is outside any function body.
    assert!(find_enclosing_symbol(text, Language::Rust, 4).is_none());
}

#[test]
fn find_enclosing_symbol_python_def() {
    let text = "def foo():\n    x = 1\n    y = 2\n\ndef bar():\n    z = 3\n";
    let sym = find_enclosing_symbol(text, Language::Python, 2).unwrap();
    assert_eq!(sym.name, "foo");
    assert_eq!(sym.kind, "fn");
    assert_eq!(sym.start_line, 0);
    // Blank line still counts as inside the block; `def bar` at line 4
    // dedents back to 0, so the block ends at line 3.
    assert_eq!(sym.end_line, 3);
}

#[test]
fn find_enclosing_symbol_python_class() {
    let text = "class Foo:\n    def method(self):\n        pass\n\nx = 1\n";
    // Cursor on the `class Foo` declaration line itself.
    let sym = find_enclosing_symbol(text, Language::Python, 0).unwrap();
    assert_eq!(sym.name, "Foo");
    assert_eq!(sym.kind, "class");
    assert_eq!(sym.start_line, 0);
    assert_eq!(sym.end_line, 3);
}

#[test]
fn find_enclosing_symbol_typescript_function() {
    let text = "function foo() {\n    const x = 1;\n    return x;\n}\n";
    let sym = find_enclosing_symbol(text, Language::TypeScript, 2).unwrap();
    assert_eq!(sym.name, "foo");
    assert_eq!(sym.kind, "fn");
    assert_eq!(sym.start_line, 0);
    assert_eq!(sym.end_line, 3);
}

#[test]
fn find_enclosing_symbol_markdown_heading() {
    let text = "# Title\n\n## Section\n\nContent here.\n\n# Next\n";
    let sym = find_enclosing_symbol(text, Language::Markdown, 3).unwrap();
    assert_eq!(sym.name, "Section");
    assert_eq!(sym.kind, "heading");
    assert_eq!(sym.start_line, 2);
    // The section runs until the next same-or-higher heading ("# Next").
    assert_eq!(sym.end_line, 5);
}

#[test]
fn find_enclosing_symbol_nested_blocks() {
    let text = "fn outer() {\n    if true {\n        let x = 1;\n    }\n}\n";
    // Cursor on line 2 is inside both `outer` and `if` — but `if` isn't a
    // symbol, so we get `outer`.
    let sym = find_enclosing_symbol(text, Language::Rust, 2).unwrap();
    assert_eq!(sym.name, "outer");
    assert_eq!(sym.start_line, 0);
    assert_eq!(sym.end_line, 4);
}

#[test]
fn extract_symbol_slice_caps_at_max_lines() {
    let sym = EnclosingSymbol {
        name: "foo".to_string(),
        kind: "fn",
        start_line: 0,
        end_line: 10,
    };
    let text = (0..=10)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let slice = extract_symbol_slice(&text, &sym, 5);
    let slice_lines: Vec<&str> = slice.split('\n').collect();
    assert_eq!(slice_lines.len(), 6); // 5 lines + truncation marker
    assert_eq!(slice_lines[0], "line 0");
    assert_eq!(slice_lines[4], "line 4");
    assert_eq!(slice_lines[5], "// … truncated");
}

#[test]
fn extract_symbol_slice_under_max_lines() {
    let sym = EnclosingSymbol {
        name: "foo".to_string(),
        kind: "fn",
        start_line: 0,
        end_line: 2,
    };
    let text = "a\nb\nc\n";
    let slice = extract_symbol_slice(text, &sym, 160);
    assert_eq!(slice, "a\nb\nc");
}
