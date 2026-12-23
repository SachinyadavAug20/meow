//! Pure-Rust workspace-wide symbol scanner.
//!
//! Walks a workspace directory, skipping VCS/build dirs and oversized files,
//! maps each file's extension to a [`Language`], and delegates to
//! [`meow_core::symbols::extract_symbols`] for per-file extraction.
//! Capped at `max_symbols` (default 2,000) to bound memory on large repos.

use meow_core::language::Language;
use meow_core::symbols::SymbolKind;
use std::path::Path;

#[cfg(test)]
use std::path::PathBuf;

/// One symbol found anywhere in the workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSymbol {
    pub name: String,
    pub kind: SymbolKind,
    /// Path relative to the workspace root.
    pub rel_path: String,
    /// 0-based line index of the symbol's declaration.
    pub line: usize,
}

/// Default cap on symbols returned by [`scan_workspace_symbols`] (keeps RAM
/// bounded on multi-GB workspaces).
pub const DEFAULT_MAX_SYMBOLS: usize = 2_000;

/// Max file size in bytes to scan (skip files larger than 256 KB).
const MAX_FILE_BYTES: u64 = 256 * 1024;

/// Directories to skip during the workspace walk.
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".meow", "dist", "build"];

/// Map a file extension to a [`Language`].
fn extension_to_language(ext: &str) -> Option<Language> {
    match ext {
        "rs" => Some(Language::Rust),
        "toml" => Some(Language::Toml),
        "ts" | "tsx" => Some(Language::TypeScript),
        "js" | "jsx" | "mjs" | "cjs" => Some(Language::JavaScript),
        "py" => Some(Language::Python),
        "go" => Some(Language::Go),
        "json" | "jsonc" | "json5" => Some(Language::Json),
        "md" | "markdown" | "mdx" => Some(Language::Markdown),
        "c" | "h" | "m" => Some(Language::C),
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "mm" => Some(Language::Cpp),
        "cs" => Some(Language::CSharp),
        "java" => Some(Language::Java),
        "kt" | "kts" => Some(Language::Kotlin),
        "swift" => Some(Language::Swift),
        "zig" => Some(Language::Zig),
        "dart" => Some(Language::Dart),
        "scala" | "sc" => Some(Language::Scala),
        "rb" | "erb" => Some(Language::Ruby),
        "php" | "phtml" => Some(Language::Php),
        "lua" => Some(Language::Lua),
        "ex" | "exs" => Some(Language::Elixir),
        "hs" | "lhs" => Some(Language::Haskell),
        "r" | "rmd" => Some(Language::R),
        "jl" => Some(Language::Julia),
        "sql" => Some(Language::Sql),
        "yaml" | "yml" => Some(Language::Yaml),
        "sh" | "bash" | "zsh" | "fish" | "ksh" => Some(Language::Shell),
        "nix" => Some(Language::Nix),
        "tf" | "tfvars" | "hcl" => Some(Language::Terraform),
        "graphql" | "gql" => Some(Language::Graphql),
        "wasm" => Some(Language::Wasm),
        "diff" | "patch" => Some(Language::Diff),
        _ => None,
    }
}

/// Should `dir_name` be skipped during the workspace walk?
fn skip_dir(dir_name: &str) -> bool {
    SKIP_DIRS.contains(&dir_name)
}

/// Scan `root` for workspace symbols, returning at most `max_symbols`.
///
/// Files are visited in directory order. Once `max_symbols` symbols have been
/// collected, scanning stops cleanly.
pub fn scan_workspace_symbols(root: &Path, max_symbols: usize) -> Vec<WorkspaceSymbol> {
    let mut out: Vec<WorkspaceSymbol> = Vec::new();
    let _ = _scan_recursive(root, root, &mut out, max_symbols);
    out
}

/// Recursive walk helper. Returns `true` if the cap was reached and scanning
/// should stop.
fn _scan_recursive(
    root: &Path,
    dir: &Path,
    out: &mut Vec<WorkspaceSymbol>,
    max_symbols: usize,
) -> bool {
    if out.len() >= max_symbols {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|a| a.file_name());
    for entry in entries {
        if out.len() >= max_symbols {
            return true;
        }
        let path = entry.path();
        let file_name = entry.file_name();
        let file_name_str = match file_name.to_str() {
            Some(s) => s,
            None => continue,
        };
        if path.is_dir() {
            if skip_dir(file_name_str) {
                continue;
            }
            if _scan_recursive(root, &path, out, max_symbols) {
                return true;
            }
        } else if path.is_file() {
            let Ok(metadata) = path.metadata() else {
                continue;
            };
            if metadata.len() > MAX_FILE_BYTES {
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let Some(language) = extension_to_language(ext) else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel_path = rel.to_string_lossy().to_string();
            for sym in meow_core::symbols::extract_symbols(&text, language) {
                out.push(WorkspaceSymbol {
                    name: sym.name,
                    kind: sym.kind,
                    rel_path: rel_path.clone(),
                    line: sym.line,
                });
                if out.len() >= max_symbols {
                    return true;
                }
            }
        }
    }
    false
}

/// Convenience: scan with the default cap of 2,000 symbols.
pub fn scan_workspace_symbols_default(root: &Path) -> Vec<WorkspaceSymbol> {
    scan_workspace_symbols(root, DEFAULT_MAX_SYMBOLS)
}

/// Filter symbols by query with prefix-boosted, case-insensitive ranking.
///
/// Prefix matches (symbol name starts with query) rank before substring
/// matches. Results are capped at `limit`.
pub fn filter_workspace_symbols<'a>(
    items: &'a [WorkspaceSymbol],
    query: &str,
    limit: usize,
) -> Vec<&'a WorkspaceSymbol> {
    if items.is_empty() || query.is_empty() {
        return items.iter().take(limit).collect();
    }
    let q = query.to_lowercase();
    let mut prefix_matches: Vec<&WorkspaceSymbol> = Vec::new();
    let mut substring_matches: Vec<&WorkspaceSymbol> = Vec::new();
    for item in items {
        let name = item.name.to_lowercase();
        if name.starts_with(&q) {
            prefix_matches.push(item);
        } else if name.contains(&q) {
            substring_matches.push(item);
        }
    }
    let mut result: Vec<&WorkspaceSymbol> = Vec::new();
    result.extend(prefix_matches.into_iter().take(limit));
    let remaining = limit.saturating_sub(result.len());
    if remaining > 0 {
        result.extend(substring_matches.into_iter().take(remaining));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_workspace(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "meow-ws-symbols-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn scans_rust_and_python_symbols() {
        let root = temp_workspace("rust_python");
        fs::write(
            root.join("lib.rs"),
            "fn foo() {}\nstruct Bar {\n x: i32\n}\n",
        )
        .unwrap();
        fs::write(
            root.join("mod.py"),
            "def hello():\n    pass\nclass World:\n    pass\n",
        )
        .unwrap();
        let syms = scan_workspace_symbols_default(&root);
        let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
        assert!(names.contains(&"foo".to_string()));
        assert!(names.contains(&"Bar".to_string()));
        assert!(names.contains(&"hello".to_string()));
        assert!(names.contains(&"World".to_string()));
    }

    #[test]
    fn skips_target_and_node_modules() {
        let root = temp_workspace("skip_dirs");
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("target").join("dep.rs"), "fn dep() {}\n").unwrap();
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::write(
            root.join("node_modules").join("pkg.js"),
            "function pkg() {}\n",
        )
        .unwrap();
        fs::write(root.join("keep.rs"), "fn keep() {}\n").unwrap();
        let syms = scan_workspace_symbols_default(&root);
        let names: Vec<String> = syms.iter().map(|s| s.name.clone()).collect();
        assert!(!names.contains(&"dep".to_string()));
        assert!(!names.contains(&"pkg".to_string()));
        assert!(names.contains(&"keep".to_string()));
    }

    #[test]
    fn respects_max_symbols_cap() {
        let root = temp_workspace("cap");
        for i in 0..50 {
            fs::write(
                root.join(format!("mod_{i}.rs")),
                format!("fn sym_{i}() {{}}\n"),
            )
            .unwrap();
        }
        let syms = scan_workspace_symbols(&root, 10);
        assert_eq!(syms.len(), 10);
    }

    #[test]
    fn prefix_matches_rank_before_substring() {
        let root = temp_workspace("rank");
        fs::write(
            root.join("a.rs"),
            "fn prefix_foo() {}\nfn myprefix_foo() {}\n",
        )
        .unwrap();
        let syms = scan_workspace_symbols_default(&root);
        let filtered = filter_workspace_symbols(&syms, "prefix", 10);
        // "prefix_foo" starts with "prefix" → ranked first.
        assert_eq!(filtered[0].name, "prefix_foo");
    }

    #[test]
    fn is_case_insensitive() {
        let root = temp_workspace("case");
        fs::write(root.join("a.rs"), "fn MySymbol() {}\n").unwrap();
        let syms = scan_workspace_symbols_default(&root);
        let filtered = filter_workspace_symbols(&syms, "mysymbol", 10);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "MySymbol");
    }

    #[test]
    fn empty_query_returns_all_capped() {
        let root = temp_workspace("empty_query");
        for i in 0..5 {
            fs::write(root.join(format!("m_{i}.rs")), format!("fn s_{i}() {{}}\n")).unwrap();
        }
        let syms = scan_workspace_symbols_default(&root);
        let filtered = filter_workspace_symbols(&syms, "", 3);
        assert_eq!(filtered.len(), 3);
    }
}
