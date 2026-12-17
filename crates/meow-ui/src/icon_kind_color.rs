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
            "svg" => (IconKind::Svg, COLOR_IMAGE),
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
