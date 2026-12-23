//! Pure-Rust code snippet engine for `meow-core`.
//!
//! Provides built-in snippets for common languages plus optional project-local
//! snippets from `<root>/.meow/snippets.json`. Zero dependencies beyond `std`
//! and `serde`.

use serde::{Deserialize, Serialize};

use crate::Language;

/// One code snippet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeSnippet {
    /// Short prefix typed to trigger the snippet (e.g. `fn`, `def`).
    pub prefix: String,
    /// Human-readable label shown in the picker.
    pub label: String,
    /// Language this snippet applies to (e.g. `Rust`, `Python`).
    pub language: String,
    /// Snippet body with `\n` line separators and leading indentation.
    pub body: String,
}

/// Built-in snippets for a given `Language`.
pub fn builtin_snippets_for(language: Language) -> Vec<CodeSnippet> {
    match language {
        Language::Rust => vec![
            CodeSnippet {
                prefix: "fn".to_string(),
                label: "Function".to_string(),
                language: "Rust".to_string(),
                body: "fn ${1:name}(${2:args}) -> ${3:ReturnType} {\n    ${4:// body}\n}"
                    .to_string(),
            },
            CodeSnippet {
                prefix: "test".to_string(),
                label: "Test function".to_string(),
                language: "Rust".to_string(),
                body: "#[test]\nfn ${1:test_name}() {\n    ${2:// body}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "struct".to_string(),
                label: "Struct".to_string(),
                language: "Rust".to_string(),
                body: "pub struct ${1:Name} {\n    ${2:field}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "enum".to_string(),
                label: "Enum".to_string(),
                language: "Rust".to_string(),
                body: "pub enum ${1:Name} {\n    ${2:Variant}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "impl".to_string(),
                label: "Impl block".to_string(),
                language: "Rust".to_string(),
                body: "impl ${1:Name} {\n    ${2:// body}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "match".to_string(),
                label: "Match expression".to_string(),
                language: "Rust".to_string(),
                body:
                    "match ${1:expr} {\n    ${2:pattern} => ${3:body},\n    _ => ${4:fallback},\n}"
                        .to_string(),
            },
        ],
        Language::TypeScript | Language::JavaScript => vec![
            CodeSnippet {
                prefix: "fn".to_string(),
                label: "Function".to_string(),
                language: "JavaScript/TypeScript".to_string(),
                body: "function ${1:name}(${2:args}) {\n    ${3:// body}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "afn".to_string(),
                label: "Async function".to_string(),
                language: "JavaScript/TypeScript".to_string(),
                body: "async function ${1:name}(${2:args}) {\n    ${3:// body}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "iface".to_string(),
                label: "Interface".to_string(),
                language: "JavaScript/TypeScript".to_string(),
                body: "interface ${1:Name} {\n    ${2:prop}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "try".to_string(),
                label: "Try/catch".to_string(),
                language: "JavaScript/TypeScript".to_string(),
                body: "try {\n    ${1:// body}\n} catch (${2:error}) {\n    ${3:// handle}\n}"
                    .to_string(),
            },
        ],
        Language::Python => vec![
            CodeSnippet {
                prefix: "def".to_string(),
                label: "Function".to_string(),
                language: "Python".to_string(),
                body: "def ${1:name}(${2:args}):\n    ${3:# body}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "cls".to_string(),
                label: "Class".to_string(),
                language: "Python".to_string(),
                body:
                    "class ${1:Name}:\n    def __init__(self, ${2:args}):\n        ${3:# body}\n}"
                        .to_string(),
            },
            CodeSnippet {
                prefix: "main".to_string(),
                label: "Main guard".to_string(),
                language: "Python".to_string(),
                body: "if __name__ == \"__main__\":\n    ${1:# body}\n}".to_string(),
            },
        ],
        Language::Go => vec![
            CodeSnippet {
                prefix: "func".to_string(),
                label: "Function".to_string(),
                language: "Go".to_string(),
                body: "func ${1:name}(${2:args}) ${3:ReturnType} {\n    ${4:# body}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "iferr".to_string(),
                label: "If err != nil".to_string(),
                language: "Go".to_string(),
                body: "if ${1:err} != nil {\n    ${2:# handle}\n}".to_string(),
            },
            CodeSnippet {
                prefix: "test".to_string(),
                label: "Test function".to_string(),
                language: "Go".to_string(),
                body: "func Test${1:Name}(t *testing.T) {\n    ${2:# body}\n}".to_string(),
            },
        ],
        _ => Vec::new(),
    }
}

/// Load optional project-local snippets from `<root>/.meow/snippets.json`.
///
/// Returns an empty vector when the file is missing or malformed, so a
/// missing config never breaks snippet insertion.
pub fn load_workspace_snippets(root: &std::path::Path) -> Vec<CodeSnippet> {
    let path = root.join(".meow").join("snippets.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(snippets) = serde_json::from_str::<Vec<CodeSnippet>>(&text) else {
        return Vec::new();
    };
    snippets
}

/// Indent every line of `body` after the first to match `base_indent` (the
/// leading whitespace of the cursor's current line).
///
/// The first line is inserted at the cursor's existing indentation; subsequent
/// lines are shifted right by `base_indent` so multi-line snippets align
/// cleanly.
pub fn indent_snippet_body(body: &str, base_indent: &str) -> String {
    let mut lines = body.lines();
    let Some(first) = lines.next() else {
        return String::new();
    };
    let mut out = first.to_string();
    for line in lines {
        if line.is_empty() {
            out.push('\n');
        } else {
            out.push('\n');
            out.push_str(base_indent);
            out.push_str(line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_builtin_snippets() {
        let snippets = builtin_snippets_for(Language::Rust);
        let prefixes: Vec<&str> = snippets.iter().map(|s| s.prefix.as_str()).collect();
        assert!(prefixes.contains(&"fn"));
        assert!(prefixes.contains(&"test"));
        assert!(prefixes.contains(&"struct"));
        assert!(prefixes.contains(&"enum"));
        assert!(prefixes.contains(&"impl"));
        assert!(prefixes.contains(&"match"));
    }

    #[test]
    fn python_builtin_snippets() {
        let snippets = builtin_snippets_for(Language::Python);
        let prefixes: Vec<&str> = snippets.iter().map(|s| s.prefix.as_str()).collect();
        assert!(prefixes.contains(&"def"));
        assert!(prefixes.contains(&"cls"));
        assert!(prefixes.contains(&"main"));
    }

    #[test]
    fn go_builtin_snippets() {
        let snippets = builtin_snippets_for(Language::Go);
        let prefixes: Vec<&str> = snippets.iter().map(|s| s.prefix.as_str()).collect();
        assert!(prefixes.contains(&"func"));
        assert!(prefixes.contains(&"iferr"));
        assert!(prefixes.contains(&"test"));
    }

    #[test]
    fn unknown_language_returns_empty() {
        let snippets = builtin_snippets_for(Language::PlainText);
        assert!(snippets.is_empty());
    }

    #[test]
    fn indent_snippet_body_multi_line() {
        let body = "line one\nline two\nline three";
        let indented = indent_snippet_body(body, "    ");
        assert_eq!(indented, "line one\n    line two\n    line three");
    }

    #[test]
    fn indent_snippet_body_single_line() {
        let indented = indent_snippet_body("just one", "  ");
        assert_eq!(indented, "just one");
    }

    #[test]
    fn load_workspace_snippets_missing_file() {
        let dir = std::env::temp_dir().join(format!("meow-snippets-test-{}", std::process::id()));
        let snippets = load_workspace_snippets(&dir);
        assert!(snippets.is_empty());
    }

    #[test]
    fn load_workspace_snippets_corrupt_json() {
        let dir = std::env::temp_dir().join(format!("meow-snippets-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".meow")).unwrap();
        std::fs::write(dir.join(".meow/snippets.json"), "{not valid json").unwrap();
        let snippets = load_workspace_snippets(&dir);
        assert!(snippets.is_empty());
    }
}
