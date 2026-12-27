//! Unit tests for the generic tokenizer's `generic_ops` module (preprocessor
//! directives, operators, UTF-8, edge cases).
//!
//! These tests guard against panics on empty lines, end-of-line punctuation,
//! truncated multi-char operators, and multibyte UTF-8 input.

use crate::syntax::{LangSpec, TokenKind, generic::highlight_with_spec};

fn cpp_spec() -> LangSpec {
    LangSpec {
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        hash_comment: false,
        keywords: &[
            "alignas",
            "alignof",
            "asm",
            "auto",
            "bool",
            "break",
            "case",
            "catch",
            "char",
            "char16_t",
            "char32_t",
            "class",
            "compl",
            "const",
            "constexpr",
            "const_cast",
            "continue",
            "decltype",
            "default",
            "delete",
            "do",
            "double",
            "dynamic_cast",
            "else",
            "enum",
            "explicit",
            "export",
            "extern",
            "false",
            "float",
            "for",
            "friend",
            "goto",
            "if",
            "inline",
            "int",
            "long",
            "mutable",
            "namespace",
            "new",
            "noexcept",
            "nullptr",
            "operator",
            "or",
            "private",
            "protected",
            "public",
            "register",
            "reinterpret_cast",
            "return",
            "short",
            "signed",
            "sizeof",
            "static",
            "static_assert",
            "static_cast",
            "struct",
            "switch",
            "template",
            "this",
            "thread_local",
            "throw",
            "true",
            "try",
            "typedef",
            "typeid",
            "typename",
            "union",
            "unsigned",
            "using",
            "virtual",
            "void",
            "volatile",
            "wchar_t",
            "while",
        ],
        types: &[
            "char", "short", "int", "long", "float", "double", "void", "bool", "wchar_t", "size_t",
            "NULL", "nullptr",
        ],
        case_insensitive_keywords: false,
        tick_strings: false,
    }
}

/// Bare `#` at end of line must not panic on `chars[dir_start]` (dir_start == n).
#[test]
fn cpp_preprocessor_bare_hash_no_panic() {
    let spec = cpp_spec();
    for line in ["#", "# ", "#\t", "#  "] {
        let spans = highlight_with_spec(line, spec);
        // Must not panic; bare `#` is not a directive, so no spans from it.
        for s in &spans {
            assert!(s.start_byte < s.end_byte, "empty span for {line:?}: {s:?}");
            assert!(
                s.end_byte <= line.len(),
                "span beyond line for {line:?}: {s:?}"
            );
        }
    }
}

/// Every 1-char ASCII punctuation line must not panic in the generic tokenizer.
#[test]
fn cpp_one_char_punctuation_no_panic() {
    let spec = cpp_spec();
    for ch in ";:,./<>+=-&|!@#%^*'`\"\\[]{}".chars() {
        let line = ch.to_string();
        let spans = highlight_with_spec(&line, spec);
        for s in &spans {
            assert!(s.start_byte < s.end_byte);
            assert!(s.end_byte <= line.len());
        }
    }
}

/// Truncated multi-char operators must not panic.
#[test]
fn cpp_truncated_operators_no_panic() {
    let spec = cpp_spec();
    for line in [
        "<", ">", "=", "!", "&", "|", "+", "-", ".", "<=", ">=", "==", "!=", "<<",
    ] {
        let spans = highlight_with_spec(line, spec);
        for s in &spans {
            assert!(s.start_byte < s.end_byte, "empty span for {line:?}");
            assert!(s.end_byte <= line.len(), "span beyond line for {line:?}");
        }
    }
}

/// UTF-8 characters must not panic in the generic tokenizer.
#[test]
fn cpp_utf8_no_panic() {
    let spec = cpp_spec();
    for line in ["αβγ", "こんにちは", "🦀 ferris", "std::cout << \"héllo\""] {
        let spans = highlight_with_spec(line, spec);
        for s in &spans {
            assert!(s.start_byte < s.end_byte, "empty span for {line:?}");
            assert!(s.end_byte <= line.len(), "span beyond line for {line:?}");
        }
    }
}

/// `using namespace std;` must not panic and should highlight correctly.
#[test]
fn cpp_using_namespace_std() {
    let spec = cpp_spec();
    let line = "using namespace std;";
    let spans = highlight_with_spec(line, spec);

    let labeled: Vec<(TokenKind, &str)> = spans
        .iter()
        .map(|s| (s.kind, &line[s.start_byte..s.end_byte]))
        .collect();

    // `using` → Keyword
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Keyword && *t == "using"),
        "using should be Keyword, got {labeled:?}"
    );
    // `namespace` → Keyword
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Keyword && *t == "namespace"),
        "namespace should be Keyword, got {labeled:?}"
    );
    // `std` → Plain (identifier, not in C++ keywords/types list)
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Plain && *t == "std"),
        "std should be Plain, got {labeled:?}"
    );
    // `;` → Punctuation
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Punctuation && *t == ";"),
        "; should be Punctuation, got {labeled:?}"
    );
}

/// Run every 1-char ASCII punctuation through every syntax tokenizer that
/// uses the generic data-driven path, ensuring no panics.
#[test]
fn all_tokenizers_one_char_punctuation_no_panic() {
    use crate::Language;
    use crate::syntax::generic::highlight_generic;

    // Languages handled by the generic data-driven tokenizer.
    let langs = [
        Language::C,
        Language::Cpp,
        Language::CSharp,
        Language::Java,
        Language::Kotlin,
        Language::Swift,
        Language::Zig,
        Language::Ruby,
        Language::Php,
        Language::Lua,
        Language::Elixir,
        Language::Haskell,
        Language::R,
        Language::Julia,
        Language::Dart,
        Language::Scala,
        Language::Sql,
        Language::Nix,
        Language::Terraform,
        Language::Graphql,
        Language::Wasm,
        Language::Shell,
        Language::Dockerfile,
        Language::Makefile,
        Language::Env,
    ];

    for ch in ";:,./<>+=-&|!@#%^*'`\"\\[]{}".chars() {
        let line = ch.to_string();
        for lang in langs {
            let spans = highlight_generic(&line, lang).unwrap_or_default();
            for s in &spans {
                assert!(
                    s.start_byte < s.end_byte,
                    "{lang:?} line {line:?} empty span"
                );
                assert!(
                    s.end_byte <= line.len(),
                    "{lang:?} line {line:?} span beyond line"
                );
            }
        }
    }
}

/// `using namespace std;` through every generic tokenizer must not panic.
#[test]
fn all_tokenizers_using_namespace_std_no_panic() {
    use crate::Language;
    use crate::syntax::generic::highlight_generic;

    let langs = [
        Language::C,
        Language::Cpp,
        Language::CSharp,
        Language::Java,
        Language::Kotlin,
        Language::Swift,
        Language::Zig,
        Language::Ruby,
        Language::Php,
        Language::Lua,
        Language::Elixir,
        Language::Haskell,
        Language::R,
        Language::Julia,
        Language::Dart,
        Language::Scala,
        Language::Sql,
        Language::Nix,
        Language::Terraform,
        Language::Graphql,
        Language::Wasm,
        Language::Shell,
        Language::Dockerfile,
        Language::Makefile,
        Language::Env,
    ];

    let line = "using namespace std;";
    for lang in langs {
        let spans = highlight_generic(line, lang).unwrap_or_default();
        for s in &spans {
            assert!(s.start_byte < s.end_byte, "{lang:?} empty span");
            assert!(s.end_byte <= line.len(), "{lang:?} span beyond line");
        }
    }
}
