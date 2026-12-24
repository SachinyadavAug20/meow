//! Unit tests for the generic tokenizer.
//!
//! Extracted from `generic.rs` to keep that module under the LOC cap.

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

#[test]
fn cpp_main_highlighting() {
    let spec = cpp_spec();
    let line = r#"int main() { std::cout << "Hello, Meow!" << std::endl; return 0; }"#;
    let spans = highlight_with_spec(line, spec);

    // Collect (kind, text) pairs for assertions.
    let labeled: Vec<(TokenKind, &str)> = spans
        .iter()
        .map(|s| (s.kind, &line[s.start_byte..s.end_byte]))
        .collect();

    // `int` → Type
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Type && *t == "int"),
        "int should be Type, got {labeled:?}"
    );
    // `main` → Function (identifier followed by `(`)
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Function && *t == "main"),
        "main should be Function, got {labeled:?}"
    );
    // `std` → Type/Property (namespace qualifier before `::`)
    assert!(
        labeled
            .iter()
            .any(|(k, t)| (*k == TokenKind::Type || *k == TokenKind::Property) && *t == "std"),
        "std should be Type/Property, got {labeled:?}"
    );
    // `::` → Operator
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Operator && *t == "::"),
        ":: should be Operator, got {labeled:?}"
    );
    // `cout` → Property
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Property && *t == "cout"),
        "cout should be Property, got {labeled:?}"
    );
    // `<<` → Operator
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Operator && *t == "<<"),
        "<< should be Operator, got {labeled:?}"
    );
    // `"Hello, Meow!"` → String
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::String && *t == "\"Hello, Meow!\""),
        "string should be String, got {labeled:?}"
    );
    // `return` → Keyword
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Keyword && *t == "return"),
        "return should be Keyword, got {labeled:?}"
    );
    // `0` → Number
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Number && *t == "0"),
        "0 should be Number, got {labeled:?}"
    );
}

#[test]
fn cpp_preprocessor_highlighting() {
    let spec = cpp_spec();
    let line = r#"#include <iostream>"#;
    let spans = highlight_with_spec(line, spec);

    let labeled: Vec<(TokenKind, &str)> = spans
        .iter()
        .map(|s| (s.kind, &line[s.start_byte..s.end_byte]))
        .collect();

    // `#include` → Macro
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Macro && *t == "#include"),
        "#include should be Macro, got {labeled:?}"
    );
    // `<iostream>` → String
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::String && *t == "<iostream>"),
        "<iostream> should be String, got {labeled:?}"
    );
}

#[test]
fn cpp_operators() {
    let spec = cpp_spec();
    let line = "a << b >> c && d || e == f != g <= h >= i";
    let spans = highlight_with_spec(line, spec);

    let ops: Vec<&str> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::Operator)
        .map(|s| &line[s.start_byte..s.end_byte])
        .collect();

    assert!(ops.contains(&"<<"), "<<");
    assert!(ops.contains(&">>"), ">>");
    assert!(ops.contains(&"&&"), "&&");
    assert!(ops.contains(&"||"), "||");
    assert!(ops.contains(&"=="), "==");
    assert!(ops.contains(&"!="), "!=");
    assert!(ops.contains(&"<="), "<=");
    assert!(ops.contains(&">="), ">=");
}

#[test]
fn cpp_namespace_chain() {
    let spec = cpp_spec();
    let line = "std::vector<int> v;";
    let spans = highlight_with_spec(line, spec);

    let labeled: Vec<(TokenKind, &str)> = spans
        .iter()
        .map(|s| (s.kind, &line[s.start_byte..s.end_byte]))
        .collect();

    // `std` → Type/Property
    assert!(
        labeled
            .iter()
            .any(|(k, t)| (*k == TokenKind::Type || *k == TokenKind::Property) && *t == "std"),
        "std should be Type/Property"
    );
    // `vector` → Property
    assert!(
        labeled
            .iter()
            .any(|(k, t)| *k == TokenKind::Property && *t == "vector"),
        "vector should be Property"
    );
}

#[test]
fn cpp_unterminated_string_does_not_panic() {
    let spec = cpp_spec();
    let line = r#"std::cout << "unterminated"#;
    let spans = highlight_with_spec(line, spec);
    // Should terminate without panic; unterminated string → String to EOL.
    assert!(spans.iter().any(|s| s.kind == TokenKind::String));
}

#[test]
fn cpp_empty_line() {
    let spec = cpp_spec();
    let spans = highlight_with_spec("", spec);
    assert!(spans.is_empty());
}
