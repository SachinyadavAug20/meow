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
    Diff,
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
            "json" | "jsonc" | "json5" => Language::Json,
            "md" | "markdown" | "mdx" => Language::Markdown,
            // --- New markup ---
            "html" | "htm" => Language::Html,
            "css" | "less" | "styl" => Language::Css,
            "scss" | "sass" => Language::Scss,
            "xml" | "xsd" | "plist" | "xaml" => Language::Xml,
            "vue" => Language::Vue,
            "svelte" => Language::Svelte,
            // --- New C-family / systems ---
            "c" | "h" | "m" => Language::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hh" | "mm" => Language::Cpp,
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
            "diff" | "patch" => Language::Diff,
            "ipynb" => Language::Json,
            // No extension → check special filenames
            _ => {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    let lower = name.to_ascii_lowercase();
                    match lower.as_str() {
                        "cargo.toml" | "cargo.lock" => Language::Toml,
                        "package.json" | "tsconfig.json" => Language::Json,
                        name if name.starts_with("dockerfile") => Language::Dockerfile,
                        "makefile" | "gnumakefile" | "justfile" => Language::Makefile,
                        "vagrantfile" | "gemfile" | "rakefile" => Language::Ruby,
                        "jenkinsfile" => Language::Java,
                        "cmakelists.txt" => Language::Makefile,
                        "meson.build" => Language::PlainText,
                        ".env" | ".env.local" | ".env.development" | ".env.production" => {
                            Language::Env
                        }
                        ".bashrc" | ".zshrc" | ".profile" | ".bash_profile" => Language::Shell,
                        ".gitignore" | ".gitattributes" | ".gitmodules" => Language::PlainText,
                        ".editorconfig" => Language::PlainText,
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
            Language::Diff => "Diff",
        }
    }

    /// Map a markdown fenced-code language tag (e.g. `rust`, `ts`, `bash`,
    /// `sh`, `shell`, `zsh`, `py`, `cpp`, `c++`, `csharp`, `c#`, `cs`,
    /// `yml`, `yaml`, `dockerfile`, `docker`, `makefile`, `make`, `md`,
    /// `markdown`, `rb`, `ruby`, `go`, `golang`, `kt`, `kotlin`, `hs`,
    /// `haskell`, `ex`, `elixir`, `tf`, `hcl`, `terraform`) to a `Language`.
    ///
    /// Returns `None` for unknown tags (caller falls back to PlainText).
    pub fn from_fence_tag(tag: &str) -> Option<Language> {
        let t = tag.to_ascii_lowercase();
        match t.as_str() {
            "rust" | "rs" => Some(Language::Rust),
            "toml" => Some(Language::Toml),
            "ts" | "typescript" | "tsx" => Some(Language::TypeScript),
            "js" | "javascript" | "jsx" | "mjs" | "cjs" => Some(Language::JavaScript),
            "py" | "python" => Some(Language::Python),
            "go" | "golang" => Some(Language::Go),
            "json" | "jsonc" | "json5" => Some(Language::Json),
            "md" | "markdown" | "mdx" => Some(Language::Markdown),
            "html" | "htm" => Some(Language::Html),
            "css" | "less" | "styl" => Some(Language::Css),
            "scss" | "sass" => Some(Language::Scss),
            "xml" | "xsd" | "plist" | "xaml" => Some(Language::Xml),
            "vue" => Some(Language::Vue),
            "svelte" => Some(Language::Svelte),
            "c" | "h" | "m" => Some(Language::C),
            "cpp" | "c++" | "cc" | "cxx" | "hpp" | "hh" | "mm" => Some(Language::Cpp),
            "cs" | "csharp" | "c#" => Some(Language::CSharp),
            "java" => Some(Language::Java),
            "kt" | "kts" | "kotlin" => Some(Language::Kotlin),
            "swift" => Some(Language::Swift),
            "zig" => Some(Language::Zig),
            "dart" => Some(Language::Dart),
            "scala" | "sc" => Some(Language::Scala),
            "rb" | "ruby" => Some(Language::Ruby),
            "php" | "phtml" => Some(Language::Php),
            "lua" => Some(Language::Lua),
            "ex" | "exs" | "elixir" => Some(Language::Elixir),
            "hs" | "lhs" | "haskell" => Some(Language::Haskell),
            "r" | "rmd" => Some(Language::R),
            "jl" | "julia" => Some(Language::Julia),
            "sql" => Some(Language::Sql),
            "yaml" | "yml" => Some(Language::Yaml),
            "sh" | "bash" | "zsh" | "fish" | "ksh" | "shell" => Some(Language::Shell),
            "nix" => Some(Language::Nix),
            "tf" | "tfvars" | "hcl" | "terraform" => Some(Language::Terraform),
            "graphql" | "gql" => Some(Language::Graphql),
            "wasm" => Some(Language::Wasm),
            "dockerfile" | "docker" => Some(Language::Dockerfile),
            "makefile" | "make" => Some(Language::Makefile),
            _ => None,
        }
    }
}
