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
    // --- New markup ---
    Html,
    Css,
    Scss,
    Xml,
    Vue,
    Svelte,
    // --- New C-family / systems ---
    C,
    Cpp,
    CSharp,
    Java,
    Kotlin,
    Swift,
    Zig,
    Dart,
    Scala,
    // --- New scripting / dynamic ---
    Ruby,
    Php,
    Lua,
    Elixir,
    Haskell,
    R,
    Julia,
    // --- SQL ---
    Sql,
    Yaml,
    // --- Shell / DevOps / config ---
    Shell,
    Dockerfile,
    Makefile,
    Nix,
    Terraform,
    Graphql,
    Env,
    Wasm,
}

impl Language {
    /// Detect language from a file path (extension or filename).
    pub fn from_path(path: &Path) -> Self {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext.to_ascii_lowercase().as_str() {
            // --- Existing ---
            "rs" => Language::Rust,
            "toml" => Language::Toml,
            "ts" | "tsx" => Language::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Language::JavaScript,
            "py" => Language::Python,
            "go" => Language::Go,
            "json" => Language::Json,
            "md" | "markdown" => Language::Markdown,
            // --- New markup ---
            "html" | "htm" => Language::Html,
            "css" => Language::Css,
            "scss" | "sass" => Language::Scss,
            "xml" | "xsd" | "plist" | "xaml" => Language::Xml,
            "vue" => Language::Vue,
            "svelte" => Language::Svelte,
            // --- New C-family / systems ---
            "c" | "h" => Language::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hh" => Language::Cpp,
            "cs" => Language::CSharp,
            "java" => Language::Java,
            "kt" | "kts" => Language::Kotlin,
            "swift" => Language::Swift,
            "zig" => Language::Zig,
            "dart" => Language::Dart,
            "scala" | "sc" => Language::Scala,
            // --- New scripting / dynamic ---
            "rb" | "erb" => Language::Ruby,
            "php" | "phtml" => Language::Php,
            "lua" => Language::Lua,
            "ex" | "exs" => Language::Elixir,
            "hs" | "lhs" => Language::Haskell,
            "r" | "rmd" => Language::R,
            "jl" => Language::Julia,
            // --- SQL ---
            "sql" => Language::Sql,
            "yaml" | "yml" => Language::Yaml,
            // --- Shell / DevOps / config ---
            "sh" | "bash" | "zsh" | "fish" | "ksh" => Language::Shell,
            "nix" => Language::Nix,
            "tf" | "tfvars" | "hcl" => Language::Terraform,
            "graphql" | "gql" => Language::Graphql,
            "wasm" => Language::Wasm,
            // No extension → check special filenames
            _ => {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    let lower = name.to_ascii_lowercase();
                    match lower.as_str() {
                        "cargo.toml" | "cargo.lock" => Language::Toml,
                        "package.json" | "tsconfig.json" => Language::Json,
                        "dockerfile" | "dockerfile.prod" | "dockerfile.dev" => Language::Dockerfile,
                        "makefile" | "gnumakefile" => Language::Makefile,
                        ".env" | ".env.local" | ".env.development" | ".env.production" => {
                            Language::Env
                        }
                        ".gitignore" | ".gitattributes" | ".gitmodules" => Language::PlainText,
                        "meson.build" => Language::Terraform, // closest config-like
                        "CMakeLists.txt" => Language::Makefile,
                        _ => Language::PlainText,
                    }
                } else {
                    Language::PlainText
                }
            }
        }
    }

    /// Human-readable display name for the status bar.
    pub fn display_name(&self) -> &'static str {
        match self {
            Language::PlainText => "Text",
            Language::Rust => "Rust",
            Language::Toml => "TOML",
            Language::TypeScript => "TypeScript",
            Language::JavaScript => "JavaScript",
            Language::Python => "Python",
            Language::Go => "Go",
            Language::Json => "JSON",
            Language::Markdown => "Markdown",
            Language::Html => "HTML",
            Language::Css => "CSS",
            Language::Scss => "SCSS",
            Language::Xml => "XML",
            Language::Vue => "Vue",
            Language::Svelte => "Svelte",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::CSharp => "C#",
            Language::Java => "Java",
            Language::Kotlin => "Kotlin",
            Language::Swift => "Swift",
            Language::Zig => "Zig",
            Language::Dart => "Dart",
            Language::Scala => "Scala",
            Language::Ruby => "Ruby",
            Language::Php => "PHP",
            Language::Lua => "Lua",
            Language::Elixir => "Elixir",
            Language::Haskell => "Haskell",
            Language::R => "R",
            Language::Julia => "Julia",
            Language::Sql => "SQL",
            Language::Yaml => "YAML",
            Language::Shell => "Bash",
            Language::Dockerfile => "Dockerfile",
            Language::Makefile => "Makefile",
            Language::Nix => "Nix",
            Language::Terraform => "Terraform",
            Language::Graphql => "GraphQL",
            Language::Env => "Env",
            Language::Wasm => "Wasm",
        }
    }
}
