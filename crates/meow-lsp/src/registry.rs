//! Language-server registry: specs, binary discovery, workspace-root
//! detection, and `file://` URI helpers.

use std::path::{Path, PathBuf};

use url::Url;

/// Specification for a single language server.
#[derive(Debug, Clone)]
pub struct ServerSpec {
    pub language_id: &'static str,
    /// Primary binary to look for on `$PATH`.
    pub binary: &'static str,
    /// Args passed to the primary binary.
    pub args: &'static [&'static str],
    /// Fallback binaries tried if the primary is missing.
    pub fallback_binaries: &'static [&'static str],
    /// Files that mark a workspace root (walked upward from the file).
    pub root_markers: &'static [&'static str],
    /// Characters that trigger completion requests.
    pub trigger_chars: &'static [&'static str],
}

impl ServerSpec {
    pub fn args_for(&self, binary: &str) -> &'static [&'static str] {
        if binary == self.binary {
            self.args
        } else {
            &[]
        }
    }
}

/// All built-in language-server configurations.
pub fn all_specs() -> Vec<ServerSpec> {
    vec![
        ServerSpec {
            language_id: "rust",
            binary: "rust-analyzer",
            args: &[],
            fallback_binaries: &[],
            root_markers: &["Cargo.toml", ".git"],
            trigger_chars: &[".", ":"],
        },
        ServerSpec {
            language_id: "c",
            binary: "clangd",
            args: &[],
            fallback_binaries: &[],
            root_markers: &[
                "compile_commands.json",
                "CMakeLists.txt",
                "Makefile",
                ".git",
            ],
            trigger_chars: &[".", ">", ":"],
        },
        ServerSpec {
            language_id: "cpp",
            binary: "clangd",
            args: &[],
            fallback_binaries: &[],
            root_markers: &[
                "compile_commands.json",
                "CMakeLists.txt",
                "Makefile",
                ".git",
            ],
            trigger_chars: &[".", ">", ":"],
        },
        ServerSpec {
            language_id: "python",
            binary: "basedpyright-langserver",
            args: &["--stdio"],
            fallback_binaries: &["pyright-langserver", "pylsp"],
            root_markers: &["pyproject.toml", "setup.py", "requirements.txt", ".git"],
            trigger_chars: &["."],
        },
        ServerSpec {
            language_id: "typescript",
            binary: "typescript-language-server",
            args: &["--stdio"],
            fallback_binaries: &[],
            root_markers: &["tsconfig.json", "package.json", ".git"],
            trigger_chars: &[".", "/"],
        },
        ServerSpec {
            language_id: "javascript",
            binary: "typescript-language-server",
            args: &["--stdio"],
            fallback_binaries: &[],
            root_markers: &["tsconfig.json", "package.json", ".git"],
            trigger_chars: &[".", "/"],
        },
        ServerSpec {
            language_id: "go",
            binary: "gopls",
            args: &[],
            fallback_binaries: &[],
            root_markers: &["go.mod", ".git"],
            trigger_chars: &["."],
        },
        ServerSpec {
            language_id: "lua",
            binary: "lua-language-server",
            args: &[],
            fallback_binaries: &[],
            root_markers: &[".luarc.json", ".git"],
            trigger_chars: &[".", ":"],
        },
        ServerSpec {
            language_id: "zig",
            binary: "zls",
            args: &[],
            fallback_binaries: &[],
            root_markers: &["build.zig", ".git"],
            trigger_chars: &["."],
        },
        ServerSpec {
            language_id: "shell",
            binary: "bash-language-server",
            args: &["start"],
            fallback_binaries: &[],
            root_markers: &[".git"],
            trigger_chars: &[],
        },
        ServerSpec {
            language_id: "json",
            binary: "vscode-json-language-server",
            args: &["--stdio"],
            fallback_binaries: &[],
            root_markers: &[".git"],
            trigger_chars: &[".", "/"],
        },
        ServerSpec {
            language_id: "html",
            binary: "vscode-html-language-server",
            args: &["--stdio"],
            fallback_binaries: &[],
            root_markers: &[".git"],
            trigger_chars: &[".", "/"],
        },
        ServerSpec {
            language_id: "css",
            binary: "vscode-css-language-server",
            args: &["--stdio"],
            fallback_binaries: &[],
            root_markers: &[".git"],
            trigger_chars: &[".", "/"],
        },
    ]
}

/// Look up a spec by language id (e.g. `"rust"`, `"python"`).
pub fn spec_for_language(language_id: &str) -> Option<&'static ServerSpec> {
    static SPECS: std::sync::OnceLock<Vec<ServerSpec>> = std::sync::OnceLock::new();
    let specs = SPECS.get_or_init(all_specs);
    specs.iter().find(|s| s.language_id == language_id)
}

pub use crate::binary_discovery::find_binary_in_path;

/// Find the workspace root by walking up from `file_path`'s parent directory
/// looking for any of `markers`. Returns the directory containing the first
/// marker found, or falls back to the file's parent (absolutized when possible).
pub fn find_workspace_root(file_path: &Path, markers: &[&str]) -> PathBuf {
    let abs = absolutize_path(file_path);
    let mut dir = abs.parent().unwrap_or(Path::new("")).to_path_buf();
    // Normalize: if the path itself is a directory marker scenario, still walk.
    let mut seen = std::collections::HashSet::new();
    loop {
        if !seen.insert(dir.clone()) {
            break;
        }
        if markers.iter().any(|m| dir.join(m).exists()) {
            return dir;
        }
        if !dir.pop() {
            break;
        }
    }
    abs.parent().unwrap_or(Path::new("")).to_path_buf()
}

/// Resolve a potentially relative path into an absolute path so LSP servers
/// like `typescript-language-server` never receive invalid `file://rel/path` URIs.
fn absolutize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    if let Ok(canon) = path.canonicalize() {
        return canon;
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .unwrap_or_else(|_| path.to_path_buf())
}

/// Convert a local filesystem path to a `file://` URI with proper
/// percent-encoding.
pub fn path_to_file_uri(path: &Path) -> String {
    let abs = absolutize_path(path);
    let path_str = abs.to_string_lossy();
    // Use the `url` crate for correct percent-encoding and `file:` scheme.
    match Url::from_file_path(path_str.as_ref()) {
        Ok(u) => u.to_string(),
        Err(()) => format!("file://{}", path_str),
    }
}

/// Convert a `file://` URI back to a local filesystem path. Returns `None` if
/// the URI is not a valid `file:` URI or cannot be decoded.
pub fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
    let parsed = Url::parse(uri).ok()?;
    if parsed.scheme() != "file" {
        return None;
    }
    parsed.to_file_path().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_for_language_known_and_unknown() {
        assert!(spec_for_language("rust").is_some());
        assert!(spec_for_language("python").is_some());
        assert!(spec_for_language("rust").unwrap().binary == "rust-analyzer");
        assert!(spec_for_language("notalanguage").is_none());
    }

    #[test]
    fn rust_spec_args_and_triggers() {
        let spec = spec_for_language("rust").unwrap();
        assert_eq!(spec.language_id, "rust");
        assert_eq!(spec.binary, "rust-analyzer");
        assert!(spec.trigger_chars.contains(&"."));
        assert!(spec.trigger_chars.contains(&":"));
        assert!(spec.root_markers.contains(&"Cargo.toml"));
        assert!(spec.root_markers.contains(&".git"));
    }

    #[test]
    fn python_spec_has_stdio_args() {
        let spec = spec_for_language("python").unwrap();
        assert_eq!(spec.binary, "basedpyright-langserver");
        assert_eq!(spec.args, &["--stdio"]);
        assert!(spec.fallback_binaries.contains(&"pyright-langserver"));
    }

    #[test]
    fn find_workspace_root_walks_up() {
        let spec = spec_for_language("rust").unwrap();
        let root = std::env::current_dir().unwrap();
        let file = root.join("Cargo.toml");
        let found = find_workspace_root(&file, spec.root_markers);
        // The file's own dir contains Cargo.toml -> root is that dir.
        assert_eq!(found, file.parent().unwrap());
    }

    #[test]
    fn find_workspace_root_missing_marker_returns_parent() {
        let tmp = std::env::temp_dir().join("meow-lsp-test-root");
        let _ = std::fs::create_dir_all(&tmp);
        let file = tmp.join("deep").join("nested").join("file.rs");
        let _ = std::fs::create_dir_all(file.parent().unwrap());
        let _ = std::fs::write(&file, "");
        let found = find_workspace_root(&file, &["Cargo.toml", ".git"]);
        assert_eq!(found, file.parent().unwrap());
    }

    #[test]
    fn file_uri_round_trip_with_special_chars() {
        let path = PathBuf::from("/home/user/my project/file with spaces.rs");
        let uri = path_to_file_uri(&path);
        assert!(uri.starts_with("file://"));
        let back = file_uri_to_path(&uri).unwrap();
        assert_eq!(back, path);
    }

    #[test]
    fn file_uri_rejects_non_file_scheme() {
        assert!(file_uri_to_path("https://example.com/").is_none());
    }

    #[test]
    fn path_to_file_uri_absolutizes_relative_paths() {
        let uri = path_to_file_uri(Path::new("tests/fixtures/languages/test.ts"));
        assert!(
            uri.starts_with("file:///"),
            "URI must be absolute file:///, got {uri}"
        );
        assert!(
            !uri.starts_with("file://tests/"),
            "URI must not leave relative host segment: {uri}"
        );
    }
}
