//! Per-language formatting/indentation rules (VS Code `language-configuration.json` style).
//! `meow-core` only: no `gpui`, `tokio`, `rmpv`, or `nvim` imports.

use crate::Language;

/// Unit of indentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndentUnit {
    /// Hard tab; `width` = tab-stop width in columns.
    Tabs(usize),
    /// Soft spaces; `width` = spaces per indent level.
    Spaces(usize),
}

/// Full rule set for one `Language`.
#[derive(Debug, Clone, Copy)]
pub struct LanguageRules {
    pub language: Language,
    /// Default indentation for new/empty files (overridden by auto-detect on open).
    pub indent: IndentUnit,
    /// Line-comment prefix without trailing space (`None` = not togglable).
    pub line_comment: Option<&'static str>,
    /// Block comment pair `(opener, closer)` (`None` = none).
    pub block_comment: Option<(&'static str, &'static str)>,
    /// Auto-closing delimiter pairs `(opener, closer)`.
    pub auto_closing_pairs: &'static [(char, char)],
    /// Whether backtick (`` ` ``) is an auto-closing pair.
    pub backtick_pair: bool,
}

impl LanguageRules {
    pub fn indent_width(self) -> usize {
        match self.indent {
            IndentUnit::Tabs(w) | IndentUnit::Spaces(w) => w,
        }
    }
    pub fn uses_tabs(self) -> bool {
        matches!(self.indent, IndentUnit::Tabs(_))
    }
}

/// Look up the rule set for a `Language`.
pub fn language_rules(language: Language) -> LanguageRules {
    match language {
        // C-family brace languages: `//` / `/* */`, `()[]{}""''`.
        Language::Go => c_family(Language::Go, IndentUnit::Tabs(4), false),
        Language::Makefile => c_family(Language::Makefile, IndentUnit::Tabs(4), false),
        Language::Rust => c_family(Language::Rust, IndentUnit::Spaces(4), false),
        Language::C => c_family(Language::C, IndentUnit::Spaces(4), false),
        Language::Cpp => c_family(Language::Cpp, IndentUnit::Spaces(4), false),
        Language::CSharp => c_family(Language::CSharp, IndentUnit::Spaces(4), false),
        Language::Java => c_family(Language::Java, IndentUnit::Spaces(4), false),
        Language::Kotlin => c_family(Language::Kotlin, IndentUnit::Spaces(4), false),
        Language::Swift => c_family(Language::Swift, IndentUnit::Spaces(4), false),
        Language::Dart => c_family(Language::Dart, IndentUnit::Spaces(4), false),
        Language::Zig => c_family(Language::Zig, IndentUnit::Spaces(4), false),
        Language::Php => c_family(Language::Php, IndentUnit::Spaces(4), false),
        Language::Scala => c_family(Language::Scala, IndentUnit::Spaces(4), false),
        // 2-space brace / markup languages.
        Language::TypeScript => c_family(Language::TypeScript, IndentUnit::Spaces(2), true),
        Language::JavaScript => c_family(Language::JavaScript, IndentUnit::Spaces(2), true),
        Language::Json => c_family(Language::Json, IndentUnit::Spaces(2), false),
        Language::Html => htmlish(Language::Html),
        Language::Xml => htmlish(Language::Xml),
        Language::Vue => htmlish(Language::Vue),
        Language::Svelte => htmlish(Language::Svelte),
        Language::Css => cssish(Language::Css),
        Language::Scss => cssish(Language::Scss),
        Language::Graphql => cssish(Language::Graphql),
        Language::Yaml => colonish(Language::Yaml, IndentUnit::Spaces(2)),
        Language::Toml => colonish(Language::Toml, IndentUnit::Spaces(2)),
        Language::Nix => colonish(Language::Nix, IndentUnit::Spaces(2)),
        Language::Terraform => colonish(Language::Terraform, IndentUnit::Spaces(2)),
        Language::Lua => keywordish(Language::Lua, IndentUnit::Spaces(2), true),
        Language::Ruby => keywordish(Language::Ruby, IndentUnit::Spaces(2), false),
        Language::Elixir => keywordish(Language::Elixir, IndentUnit::Spaces(2), false),
        Language::Shell => shellish(Language::Shell),
        Language::Markdown => markdownish(Language::Markdown),
        // 4-space keyword / colon / block languages.
        Language::Python => pythonish(Language::Python),
        Language::Haskell => haskellish(Language::Haskell),
        Language::R => hashish(Language::R),
        Language::Julia => hashish(Language::Julia),
        Language::Sql => sqlish(Language::Sql),
        Language::Dockerfile => dockerfileish(Language::Dockerfile),
        Language::Env => envish(Language::Env),
        Language::Wasm => wasmish(Language::Wasm),
        Language::PlainText => plaintext(Language::PlainText),
        Language::Diff => plaintext(Language::Diff),
    }
}

fn c_family(language: Language, indent: IndentUnit, backtick: bool) -> LanguageRules {
    LanguageRules {
        language,
        indent,
        line_comment: Some("//"),
        block_comment: Some(("/*", "*/")),
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: backtick,
    }
}
fn htmlish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(2),
        line_comment: None,
        block_comment: Some(("<!--", "-->")),
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: false,
    }
}
fn cssish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(2),
        line_comment: None,
        block_comment: Some(("/*", "*/")),
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: false,
    }
}
fn colonish(language: Language, indent: IndentUnit) -> LanguageRules {
    LanguageRules {
        language,
        indent,
        line_comment: Some("#"),
        block_comment: None,
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: false,
    }
}
fn keywordish(language: Language, indent: IndentUnit, backtick: bool) -> LanguageRules {
    LanguageRules {
        language,
        indent,
        line_comment: Some("--"),
        block_comment: Some(("--[[", "]]")),
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: backtick,
    }
}
fn shellish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("#"),
        block_comment: None,
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: true,
    }
}
fn markdownish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(2),
        line_comment: None,
        block_comment: None,
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: true,
    }
}
fn pythonish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("#"),
        block_comment: None,
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: false,
    }
}
fn haskellish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("--"),
        block_comment: Some(("{-", "-}")),
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: false,
    }
}
fn hashish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("#"),
        block_comment: None,
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\'')],
        backtick_pair: false,
    }
}
fn sqlish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("--"),
        block_comment: Some(("/*", "*/")),
        auto_closing_pairs: &[('(', ')'), ('[', ']'), ('{', '}'), ('"', '"')],
        backtick_pair: false,
    }
}
fn dockerfileish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("#"),
        block_comment: None,
        auto_closing_pairs: &[],
        backtick_pair: false,
    }
}
fn envish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some("#"),
        block_comment: None,
        auto_closing_pairs: &[],
        backtick_pair: false,
    }
}
fn wasmish(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: Some(";"),
        block_comment: None,
        auto_closing_pairs: &[],
        backtick_pair: false,
    }
}
fn plaintext(language: Language) -> LanguageRules {
    LanguageRules {
        language,
        indent: IndentUnit::Spaces(4),
        line_comment: None,
        block_comment: None,
        auto_closing_pairs: &[],
        backtick_pair: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_uses_tabs_and_brace_pairs() {
        let r = language_rules(Language::Go);
        assert!(r.uses_tabs());
        assert_eq!(r.indent_width(), 4);
        assert_eq!(r.line_comment, Some("//"));
        assert_eq!(r.block_comment, Some(("/*", "*/")));
        assert!(r.auto_closing_pairs.contains(&('(', ')')));
    }

    #[test]
    fn javascript_uses_2_spaces_and_backtick() {
        let r = language_rules(Language::JavaScript);
        assert!(!r.uses_tabs());
        assert_eq!(r.indent_width(), 2);
        assert!(r.backtick_pair);
    }

    #[test]
    fn python_uses_4_spaces_hash_comment() {
        let r = language_rules(Language::Python);
        assert_eq!(r.indent_width(), 4);
        assert_eq!(r.line_comment, Some("#"));
        assert_eq!(r.block_comment, None);
    }

    #[test]
    fn html_uses_block_comment_only() {
        let r = language_rules(Language::Html);
        assert_eq!(r.line_comment, None);
        assert_eq!(r.block_comment, Some(("<!--", "-->")));
    }

    #[test]
    fn plaintext_has_no_pairs() {
        let r = language_rules(Language::PlainText);
        assert!(r.auto_closing_pairs.is_empty());
        assert_eq!(r.line_comment, None);
    }
}
