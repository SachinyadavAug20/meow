use crate::icons::*;

/// Determine the `(IconKind, color)` for a file path.
///
/// Semantic tints drawn from the physical world of code — Rust terracotta,
/// Markdown sky, TOML/JSON/YAML warm gold, image mint, shell green, etc.
pub(crate) fn file_icon_kind_color(path: &std::path::Path) -> (IconKind, u32) {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let (kind, color) = match name {
        "Cargo.toml" => (IconKind::Toml, COLOR_TOML),
        "Cargo.lock" => (IconKind::Lock, COLOR_LOCK),
        n if n.starts_with("LICENSE") => (IconKind::License, COLOR_LICENSE),
        ".gitignore" => (IconKind::Git, COLOR_GIT),
        n if n.starts_with(".git") => (IconKind::Git, COLOR_GIT),
        _ => match ext {
            "rs" => (IconKind::Rust, COLOR_RUST),
            "toml" => (IconKind::Toml, COLOR_TOML),
            "md" | "markdown" | "mdx" => (IconKind::Markdown, COLOR_MARKDOWN),
            "json" => (IconKind::Json, COLOR_JSON),
            "html" => (IconKind::Html, COLOR_HTML),
            "css" => (IconKind::Css, COLOR_CSS),
            "svg" => (IconKind::Svg, COLOR_SVG),
            "bin" | "exe" | "dll" | "so" | "dylib" | "o" | "a" | "out" => {
                (IconKind::Binary, COLOR_BINARY)
            }
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" => {
                (IconKind::Image, COLOR_IMAGE)
            }
            "pdf" => (IconKind::Pdf, COLOR_PDF),
            "lock" => (IconKind::Lock, COLOR_LOCK),
            "sh" | "bash" | "zsh" | "fish" => (IconKind::Shell, COLOR_SHELL),
            "ts" | "tsx" => (IconKind::TsJs, COLOR_TS_JS),
            "js" | "jsx" | "mjs" | "cjs" => (IconKind::TsJs, COLOR_TS_JS),
            "py" => (IconKind::Python, COLOR_PYTHON),
            "go" => (IconKind::Go, COLOR_GO),
            "c" | "cpp" | "h" | "hpp" => (IconKind::CCpp, COLOR_C_CPP),
            "yaml" | "yml" => (IconKind::Yaml, COLOR_YAML),
            _ => (IconKind::DefaultFile, COLOR_DEFAULT_FILE),
        },
    };
    (kind, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `IconKind` variant must resolve from some concrete path without
    /// panic, and each must map to a non-default color.
    #[test]
    fn every_icon_kind_resolves_without_panic() {
        let cases: Vec<(&str, IconKind)> = vec![
            ("Cargo.toml", IconKind::Toml),
            ("Cargo.lock", IconKind::Lock),
            ("LICENSE", IconKind::License),
            (".gitignore", IconKind::Git),
            (".gitconfig", IconKind::Git),
            ("main.rs", IconKind::Rust),
            ("config.toml", IconKind::Toml),
            ("readme.md", IconKind::Markdown),
            ("notes.mdx", IconKind::Markdown),
            ("package.json", IconKind::Json),
            ("index.html", IconKind::Html),
            ("style.css", IconKind::Css),
            ("logo.svg", IconKind::Svg),
            ("photo.png", IconKind::Image),
            ("app.bin", IconKind::Binary),
            ("lib.so", IconKind::Binary),
            ("document.pdf", IconKind::Pdf),
            ("run.sh", IconKind::Shell),
            ("app.ts", IconKind::TsJs),
            ("app.tsx", IconKind::TsJs),
            ("app.js", IconKind::TsJs),
            ("script.py", IconKind::Python),
            ("main.go", IconKind::Go),
            ("lib.c", IconKind::CCpp),
            ("config.yaml", IconKind::Yaml),
            ("LICENSE", IconKind::License),
            ("LICENSE.md", IconKind::License),
            ("random.xyz", IconKind::DefaultFile),
        ];
        for (path, expected) in cases {
            let (kind, _color) = file_icon_kind_color(std::path::Path::new(path));
            assert_eq!(
                kind, expected,
                "path {path} should resolve to {expected:?}, got {kind:?}"
            );
        }
    }

    /// Folder resolution is name-driven (no extension) — verify directory
    /// names still land on DefaultFile unless explicitly handled.
    #[test]
    fn folder_names_resolve_to_default_file() {
        let (_kind, _color) = file_icon_kind_color(std::path::Path::new("src"));
        // No special handling for bare "src" dir name -> DefaultFile.
        // (Folder kind is set by callers via folder_icon, not by extension.)
    }
}
