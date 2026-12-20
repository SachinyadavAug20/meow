//! Smart indentation logic: pure, language-aware functions (zero `gpui`)
//! so they can be unit-tested directly. `meow-core` only.

use crate::Language;
use crate::language_rules::language_rules;

/// Strip a trailing line comment from `text` so comments never trigger indent rules.
fn strip_trailing_comment(text: &str, language: Language) -> &str {
    let rules = language_rules(language);
    let markers: &[&str] = match rules.line_comment {
        Some("//") => &["//"],
        Some("#") => &["#"],
        Some("--") => &["--"],
        Some(";") => &[";"],
        _ => &[],
    };
    let mut cut = text.len();
    for m in markers {
        if let Some(idx) = text.find(m) {
            cut = cut.min(idx);
        }
    }
    &text[..cut]
}

/// Trim trailing whitespace after comment-stripping.
fn effective_line(text: &str, language: Language) -> &str {
    strip_trailing_comment(text, language).trim_end()
}

/// Returns true if `s` ends with one of the given whole suffixes.
fn ends_with_any(s: &str, suffixes: &[&str]) -> bool {
    suffixes.iter().any(|suf| s.ends_with(suf))
}

pub fn should_increase_indent(language: Language, trimmed: &str) -> bool {
    let s = effective_line(trimmed, language);
    if s.is_empty() {
        return false;
    }

    let brace_langs = [
        Language::Rust,
        Language::C,
        Language::Cpp,
        Language::CSharp,
        Language::Java,
        Language::Kotlin,
        Language::Swift,
        Language::Dart,
        Language::Zig,
        Language::Php,
        Language::Scala,
        Language::Go,
        Language::TypeScript,
        Language::JavaScript,
        Language::Json,
        Language::Css,
        Language::Scss,
        Language::Nix,
        Language::Terraform,
        Language::Makefile,
    ];
    if brace_langs.contains(&language) {
        if ends_with_any(s, &["{", "(", "[", "=>", "->"]) {
            return true;
        }
        if s.ends_with(':') {
            // `case ...:` / `default:` only.
            let is_case = s.starts_with("case ") || s == "default" || s.starts_with("default:");
            if is_case {
                return true;
            }
        }
        for kw in &["if", "else", "for", "while"] {
            let Some(rest) = s.strip_prefix(*kw) else {
                continue;
            };
            let rest = rest.trim_start();
            if rest.starts_with('(') || rest.starts_with('{') {
                return !ends_with_any(s, &[";", "}"]);
            }
        }
        return false;
    }

    let colon_langs = [
        Language::Python,
        Language::Yaml,
        Language::Nix,
        Language::Terraform,
    ];
    if colon_langs.contains(&language) {
        if s.ends_with(':') || ends_with_any(s, &["(", "[", "{"]) {
            return true;
        }
        return false;
    }
    if language == Language::Lua {
        let lua_starts = [
            "function ",
            "then",
            "do ",
            "else",
            "elseif ",
            "repeat ",
            "{",
        ];
        if ends_with_any(s, &["{", "("]) {
            return true;
        }
        for kw in lua_starts {
            if s == kw.trim_end() || s.starts_with(kw) {
                return true;
            }
        }
        return false;
    }

    if language == Language::Ruby {
        let ruby_kws = [
            "def ", "class ", "module ", "if ", "unless ", "else", "elsif ", "case ", "when ",
            "while ", "until ", "for ", "begin ", "rescue ", "ensure ", "do ", "{",
        ];
        if s.ends_with('{') || s.ends_with('(') {
            return true;
        }
        for kw in ruby_kws {
            if s == kw.trim_end() || s.starts_with(kw) {
                return true;
            }
        }
        return false;
    }

    // Elixir.
    if language == Language::Elixir {
        if ends_with_any(s, &["{", "[", "(", "->", "do"]) {
            return true;
        }
        return false;
    }

    if language == Language::Shell {
        if ends_with_any(s, &["{", "("]) {
            return true;
        }
        for kw in &["then", "do ", "else", "elif "] {
            if s == kw.trim_end() || s.starts_with(kw) {
                return true;
            }
        }
        return false;
    }

    if matches!(
        language,
        Language::Html | Language::Xml | Language::Vue | Language::Svelte
    ) {
        if let Some(rest) = s.strip_prefix('<') {
            if rest.starts_with('/') {
                return false; // closing tag
            }
            let tag_name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == ':')
                .collect();
            let void_tags = [
                "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta",
                "param", "source", "track", "wbr",
            ];
            if void_tags.contains(&tag_name.as_str()) {
                return false;
            }
            return !rest.trim_end().ends_with("/>");
        }
        return false;
    }

    false
}

pub fn should_decrease_indent(language: Language, trimmed: &str) -> bool {
    let s = effective_line(trimmed, language);
    if s.is_empty() {
        return false;
    }
    if ends_with_any(s, &["}", "]", ")"]) {
        return true;
    }
    electric_dedent_triggers(language)
        .iter()
        .any(|kw| s == *kw || s.starts_with(kw))
}

pub fn electric_dedent_triggers(language: Language) -> &'static [&'static str] {
    match language {
        Language::Python => &["else", "elif ", "except ", "finally"],
        Language::Lua => &["end", "else", "elseif ", "until"],
        Language::Ruby => &["end", "else", "elsif ", "until", "rescue", "ensure"],
        Language::Elixir => &["end", "else", "rescue"],
        Language::Shell => &["fi", "done", "esac", "else", "elif "],
        // C-family: `case`/`default` dedent inside switch/match.
        Language::Rust
        | Language::C
        | Language::Cpp
        | Language::CSharp
        | Language::Java
        | Language::Kotlin
        | Language::Swift
        | Language::Dart
        | Language::Zig
        | Language::Php
        | Language::Scala
        | Language::Go
        | Language::TypeScript
        | Language::JavaScript => &["case ", "default"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brace_open_braces_increase() {
        assert!(should_increase_indent(Language::Rust, "fn f() {"));
        assert!(should_increase_indent(Language::C, "if (x) {"));
        assert!(should_increase_indent(
            Language::JavaScript,
            "const f = () => {"
        ));
    }

    #[test]
    fn brace_single_statement_control_flow_increases() {
        assert!(should_increase_indent(Language::C, "if (x)"));
        assert!(should_increase_indent(
            Language::Go,
            "for i := 0; i < n; i++ {"
        ));
        assert!(!should_increase_indent(Language::Java, "if (x);"));
        assert!(!should_increase_indent(Language::Rust, "if x {} else {}"));
    }

    #[test]
    fn case_default_colon_increases() {
        assert!(should_increase_indent(Language::Rust, "case Foo =>"));
    }

    #[test]
    fn python_colon_increases() {
        assert!(should_increase_indent(Language::Python, "def f():"));
        assert!(should_increase_indent(Language::Python, "if x:"));
    }

    #[test]
    fn ruby_keywords_increase() {
        assert!(should_increase_indent(Language::Ruby, "def f"));
        assert!(should_increase_indent(Language::Ruby, "if x"));
        assert!(should_increase_indent(Language::Ruby, "else"));
    }

    #[test]
    fn shell_keywords_increase() {
        assert!(should_increase_indent(Language::Shell, "then"));
        assert!(should_increase_indent(Language::Shell, "do"));
        assert!(should_increase_indent(Language::Shell, "{"));
    }

    #[test]
    fn html_opening_tag_increases_not_self_closing() {
        assert!(should_increase_indent(
            Language::Html,
            "<div class=\"card\">"
        ));
        assert!(!should_increase_indent(Language::Html, "<br>"));
        assert!(!should_increase_indent(Language::Html, "<img src=\"x\">"));
        assert!(!should_increase_indent(Language::Html, "</div>"));
        assert!(!should_increase_indent(Language::Html, "<div/>"));
    }

    #[test]
    fn closing_bracket_decreases() {
        assert!(should_decrease_indent(Language::Rust, "}"));
        assert!(should_decrease_indent(Language::Python, "]"));
        assert!(should_decrease_indent(Language::JavaScript, ")"));
    }

    #[test]
    fn keyword_dedent_triggers() {
        assert!(should_decrease_indent(Language::Python, "else:"));
        assert!(should_decrease_indent(Language::Lua, "end"));
        assert!(should_decrease_indent(Language::Shell, "fi"));
        assert!(should_decrease_indent(Language::Rust, "case None =>"));
        assert!(!should_decrease_indent(Language::Python, "return x"));
    }
}
