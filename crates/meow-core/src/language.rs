use std::path::Path;

/// Detected language of a buffer, used for syntax highlighting and indentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    PlainText,
    Rust,
    Toml,
    TypeScript,
    JavaScript,
    Python,
    Go,
    Json,
    Markdown,
}

impl Language {
    /// Detect language from a file path (extension or filename).
    pub fn from_path(path: &Path) -> Self {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext {
            "rs" => Language::Rust,
            "toml" => Language::Toml,
            "ts" | "tsx" => Language::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Language::JavaScript,
            "py" => Language::Python,
            "go" => Language::Go,
            "json" => Language::Json,
            "md" | "markdown" => Language::Markdown,
            _ => {
                // Check special filenames
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    match name {
                        "Cargo.toml" | "Cargo.lock" => Language::Toml,
                        "package.json" | "tsconfig.json" => Language::Json,
                        _ => Language::PlainText,
                    }
                } else {
                    Language::PlainText
                }
            }
        }
    }
}
