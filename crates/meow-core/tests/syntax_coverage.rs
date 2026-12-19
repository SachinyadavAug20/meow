//! Exhaustive syntax highlighting coverage and termination tests.
//!
//! Verifies that every language in `tests/fixtures/languages/` is detected by
//! `Language::from_path`, highlights without panicking, and produces actual
//! colored tokens (not just `Plain`). Also runs every `Language` variant
//! against adversarial inputs to prove the tokenizer can never loop or panic.

use meow_core::language::Language;
use meow_core::syntax::{NativeHighlighter, SyntaxHighlighter, TokenKind};
use std::path::PathBuf;

/// Adversarial inputs that previously caused infinite loops or panics in
/// tokenizers (unterminated comments, unterminated strings, multibyte chars).
const ADVERSARIAL_INPUTS: &[&str] = &[
    "// comment",
    "# comment",
    "/* unterminated",
    "-- sql comment",
    r#""empty""#,
    r#""unterminated"#,
    "'single'",
    "`tick`",
    r#"emoji 🚀 // 日本語 — test"#,
    "",
    "   ",
];

/// Collect every fixture file under `tests/fixtures/languages/`.
fn fixture_files() -> Vec<PathBuf> {
    // CARGO_MANIFEST_DIR is crates/meow-core; go up to project root.
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/languages");
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// Run `highlight_line` on every line of a file, counting distinct non-Plain
/// token kinds produced. Returns `(line_count, distinct_non_plain_kinds)`.
fn highlight_file(lang: Language, path: &PathBuf) -> (usize, usize) {
    let highlighter = NativeHighlighter::new();
    let contents = std::fs::read_to_string(path).unwrap_or_default();
    let mut non_plain_kinds: Vec<TokenKind> = Vec::new();
    let mut line_count = 0;
    for line in contents.lines() {
        line_count += 1;
        let spans = highlighter.highlight_line(lang, line);
        for span in &spans {
            if span.kind != TokenKind::Plain && !non_plain_kinds.contains(&span.kind) {
                non_plain_kinds.push(span.kind);
            }
        }
    }
    (line_count, non_plain_kinds.len())
}

/// Validate every `HighlightSpan` has well-formed byte boundaries.
fn assert_spans_well_formed(lang: Language, line: &str) {
    let highlighter = NativeHighlighter::new();
    let spans = highlighter.highlight_line(lang, line);
    for span in &spans {
        assert!(
            span.start_byte < span.end_byte,
            "{lang:?}: span start >= end on line {:?}",
            line
        );
        assert!(
            span.end_byte <= line.len(),
            "{lang:?}: span end > line len on line {:?}",
            line
        );
        assert!(
            line.is_char_boundary(span.start_byte),
            "{lang:?}: span start not on char boundary on line {:?}",
            line
        );
        assert!(
            line.is_char_boundary(span.end_byte),
            "{lang:?}: span end not on char boundary on line {:?}",
            line
        );
    }
}

#[test]
fn all_language_fixtures_highlight_and_terminate() {
    let files = fixture_files();
    assert!(
        !files.is_empty(),
        "no fixture files found in tests/fixtures/languages"
    );

    for path in &files {
        let lang = Language::from_path(path);

        // Every fixture file must map to a real language (not PlainText),
        // unless it's a plain `.txt` file or a file intentionally mapped to
        // PlainText (gitignore, editorconfig, meson.build).
        let is_txt = path.extension().map(|e| e == "txt").unwrap_or(false);
        let is_intentionally_plain = matches!(
            path.file_name().and_then(|n| n.to_str()),
            Some(".gitignore")
                | Some(".gitattributes")
                | Some(".gitmodules")
                | Some(".editorconfig")
                | Some("meson.build")
        );
        if !is_txt && !is_intentionally_plain {
            assert_ne!(
                lang,
                Language::PlainText,
                "{:?} should not map to PlainText",
                path
            );
        }

        // Highlighting every line must terminate without panicking.
        let (line_count, non_plain_kinds) = highlight_file(lang, path);
        assert!(line_count > 0, "{:?} should have at least one line", path);
        // Intentionally plain files (gitignore, etc.) produce no colored tokens.
        if !is_intentionally_plain {
            assert!(
                non_plain_kinds >= 1,
                "{:?} ({lang:?}) should produce at least 1 non-Plain token kind, got {non_plain_kinds}",
                path
            );
        }
    }
}

#[test]
fn adversarial_inputs_never_loop_or_panic() {
    let languages = [
        Language::Rust,
        Language::Toml,
        Language::TypeScript,
        Language::JavaScript,
        Language::Python,
        Language::Go,
        Language::Json,
        Language::Markdown,
        Language::Html,
        Language::Css,
        Language::Scss,
        Language::Xml,
        Language::Vue,
        Language::Svelte,
        Language::C,
        Language::Cpp,
        Language::CSharp,
        Language::Java,
        Language::Kotlin,
        Language::Swift,
        Language::Zig,
        Language::Dart,
        Language::Scala,
        Language::Ruby,
        Language::Php,
        Language::Lua,
        Language::Elixir,
        Language::Haskell,
        Language::R,
        Language::Julia,
        Language::Sql,
        Language::Yaml,
        Language::Shell,
        Language::Dockerfile,
        Language::Makefile,
        Language::Nix,
        Language::Terraform,
        Language::Graphql,
        Language::Env,
        Language::Wasm,
        Language::PlainText,
    ];

    for lang in languages {
        for input in ADVERSARIAL_INPUTS {
            // Highlighting adversarial input must not panic or loop forever.
            // We rely on the test harness timeout to catch infinite loops;
            // if this test hangs, the hard termination guard in the tokenizers
            // has failed.
            assert_spans_well_formed(lang, input);
        }
    }
}
