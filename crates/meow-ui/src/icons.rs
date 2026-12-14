#![allow(non_snake_case)]

use gpui::{AssetSource, IntoElement, Styled, px};

/// Tokyo Night brand colors used by the custom SVG icons.
pub const COLOR_FOLDER: u32 = 0x7aa2f7; // blue
pub const COLOR_RUST: u32 = 0xf7768e; // pink/red
pub const COLOR_TOML: u32 = 0xe0af68; // yellow/gold
pub const COLOR_MARKDOWN: u32 = 0x7dcfff; // cyan
pub const COLOR_JSON: u32 = 0xe0af68; // yellow/gold
pub const COLOR_LOCK: u32 = 0x565f89; // muted purple
pub const COLOR_GIT: u32 = 0xf7768e; // pink/red
pub const COLOR_SHELL: u32 = 0x9ece6a; // green
pub const COLOR_TS_JS: u32 = 0x7aa2f7; // blue
pub const COLOR_PYTHON: u32 = 0x9ece6a; // green
pub const COLOR_GO: u32 = 0x7dcfff; // cyan
pub const COLOR_C_CPP: u32 = 0x7aa2f7; // blue
pub const COLOR_YAML: u32 = 0xbb9af7; // purple
pub const COLOR_LICENSE: u32 = 0xe0af68; // yellow/gold
pub const COLOR_DEFAULT_FILE: u32 = 0xa9b1d6; // muted gray-blue
pub const COLOR_CAT: u32 = 0xbb9af7; // purple for cat art

/// Build a colorized SVG string at runtime.
macro_rules! svg_fn {
    ($name:ident, $viewbox:expr, $paths:expr) => {
        pub fn $name(color: u32) -> String {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{}\" fill=\"none\"><path fill=\"#{:06x}\" d=\"{}\"/></svg>",
                $viewbox, color, $paths
            )
        }
    };
}

// ── Folder icons ──────────────────────────────────────────────────────────

svg_fn!(
    SVG_FOLDER,
    "0 0 16 16",
    "M3 3h7a1 1 0 0 1 1 1v2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM3 2V1a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1v1H3z"
);
svg_fn!(
    SVG_FOLDER_OPEN,
    "0 0 16 16",
    "M3 3h10v1H3zM1 7v6a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V7a1 1 0 0 0-1-1H2a1 1 0 0 0-1 1zM13 3V2a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1v1H1z"
);
svg_fn!(
    SVG_FOLDER_SRC,
    "0 0 16 16",
    "M3 3h7a1 1 0 0 1 1 1v2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM3 2V1a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1v1H3z"
);
svg_fn!(
    SVG_FOLDER_TESTS,
    "0 0 16 16",
    "M3 3h7a1 1 0 0 1 1 1v2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM3 2V1a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1v1H3z"
);
svg_fn!(
    SVG_FOLDER_CRATES,
    "0 0 16 16",
    "M3 3h7a1 1 0 0 1 1 1v2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM3 2V1a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1v1H3z"
);
svg_fn!(
    SVG_FOLDER_GIT,
    "0 0 16 16",
    "M3 3h7a1 1 0 0 1 1 1v2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM3 2V1a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1v1H3z"
);

// ── Language / file icons ─────────────────────────────────────────────────

svg_fn!(
    SVG_RUST,
    "0 0 16 16",
    "M8 2C4.7 2 2 4.7 2 8s2.7 6 6 6 6-2.7 6-6-2.7-6-6-6zm0 10c-2.2 0-4-1.8-4-4s1.8-4 4-4 4 1.8 4 4-1.8 4-4 4z"
);
svg_fn!(SVG_TOML, "0 0 16 16", "M4 4h8v8H4zM6 6h4v4H6z");
svg_fn!(
    SVG_MARKDOWN,
    "0 0 16 16",
    "M4 2L8 14L12 2H4zM8 6L4 10H12L8 6zM8 8L4 12H12L8 8z"
);
svg_fn!(
    SVG_JSON,
    "0 0 16 16",
    "M2 2h12v12H2zM4 4l4 4 4-4M4 12l4-4 4 4"
);
svg_fn!(
    SVG_LOCK,
    "0 0 16 16",
    "M8 2a6 6 0 0 0-6 6v4a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V8a6 6 0 0 0-6-6zm0 2a4 4 0 0 1 4 4v4a2 2 0 0 0-2-2H8V8a4 4 0 0 1 4-4z"
);
svg_fn!(
    SVG_GIT_BRANCH,
    "0 0 16 16",
    "M4 6c0-1.1.9-2 2-2h4c1.1 0 2 .9 2 2s-.9 2-2 2H6c-1.1 0-2-.9-2-2zm4 2c0-1.1.9-2 2-2s2 .9 2 2-.9 2-2 2-2-.9-2-2zm0 4c0-1.1.9-2 2-2s2 .9 2 2-.9 2-2 2-2-.9-2-2z"
);
svg_fn!(
    SVG_SHELL,
    "0 0 16 16",
    "M2 10h2c.6 0 1-.4 1-1s-.4-1-1-1H2c-.6 0-1 .4-1 1s.4 1 1 1zm12-2h-2c-.6 0-1 .4-1 1s.4 1 1 1h2c.6 0 1-.4 1-1s-.4-1-1-1zM8 8h-2c-.6 0-1 .4-1 1s.4 1 1 1h2c.6 0 1-.4 1-1s-.4-1-1-1zM14 6h-2c-.6 0-1 .4-1 1s.4 1 1 1h2c.6 0 1-.4 1-1s-.4-1-1-1z"
);
svg_fn!(
    SVG_TS_JS,
    "0 0 16 16",
    "M4 2h8v4H4zM2 6h12v8H2zM8 10l4 4 4-4"
);
svg_fn!(
    SVG_PYTHON,
    "0 0 16 16",
    "M8 2C4.7 2 2 4.7 2 8c0 2.2 1.8 4 4 4s4-1.8 4-4c0-3.3-2.7-6-6-6zM8 10c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2z"
);
svg_fn!(
    SVG_GO,
    "0 0 16 16",
    "M8 2C4.7 2 2 4.7 2 8s2.7 6 6 6 6-2.7 6-6-2.7-6-6-6zm0 10c-2.2 0-4-1.8-4-4s1.8-4 4-4 4 1.8 4 4-1.8 4-4 4z"
);
svg_fn!(
    SVG_C_CPP,
    "0 0 16 16",
    "M8 2C4.7 2 2 4.7 2 8c0 3.3 2.7 6 6 6s6-2.7 6-6-2.7-6-6-6zM8 10c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2z"
);
svg_fn!(
    SVG_YAML,
    "0 0 16 16",
    "M4 2h8v12H4zM6 6l4 4 4-4M6 10l4 4 4-4"
);
svg_fn!(
    SVG_LICENSE,
    "0 0 16 16",
    "M8 2C4.7 2 2 4.7 2 8s2.7 6 6 6 6-2.7 6-6-2.7-6-6-6zM8 10c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2z"
);
svg_fn!(SVG_FILE_DEFAULT, "0 0 16 16", "M2 2h12v12H2zM8 8l4 4-4 4");

// ── UI icons ──────────────────────────────────────────────────────────────

svg_fn!(SVG_CHEVRON_RIGHT, "0 0 10 10", "M2 2l3 3-3 3");
svg_fn!(SVG_CHEVRON_DOWN, "0 0 10 10", "M2 2l3 3 3-3");
svg_fn!(SVG_CLOSE, "0 0 10 10", "M2 2l6 6M8 2L2 8");
svg_fn!(
    SVG_SEARCH,
    "0 0 10 10",
    "M8 8a3 3 0 1 1 0-6 3 3 0 0 1 0 6zm0-2a1 1 0 1 0 0-2 1 1 0 0 0 0 2z"
);
svg_fn!(
    SVG_CAT_PAW,
    "0 0 14 14",
    "M2 2c1.1 0 2 .9 2 2s-.9 2-2 2-2-.9-2-2 .9-2 2-2zm6 0c1.1 0 2 .9 2 2s-.9 2-2 2-2-.9-2-2 .9-2 2-2zm-3 6c1.1 0 2 .9 2 2s-.9 2-2 2-2-.9-2-2 .9-2 2-2z"
);

/// `MeowAssets` serves embedded SVG icons via GPUI's `AssetSource` mechanism.
///
/// Registered in `meow-app/src/main.rs` via `Application::new().with_assets(MeowAssets)`.
/// Icons are referenced by logical path (e.g. `"folder.svg"`) and resolve to
/// `ImageSource::Resource(Resource::Embedded(...))`.
#[derive(Default)]
pub struct MeowAssets;

impl AssetSource for MeowAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let svg: Option<String> = match path {
            "folder.svg" => Some(SVG_FOLDER(COLOR_FOLDER)),
            "folder_open.svg" => Some(SVG_FOLDER_OPEN(COLOR_FOLDER)),
            "folder_src.svg" => Some(SVG_FOLDER_SRC(COLOR_FOLDER)),
            "folder_tests.svg" => Some(SVG_FOLDER_TESTS(COLOR_FOLDER)),
            "folder_crates.svg" => Some(SVG_FOLDER_CRATES(COLOR_FOLDER)),
            "folder_git.svg" => Some(SVG_FOLDER_GIT(COLOR_GIT)),
            "rust.svg" => Some(SVG_RUST(COLOR_RUST)),
            "toml.svg" => Some(SVG_TOML(COLOR_TOML)),
            "markdown.svg" => Some(SVG_MARKDOWN(COLOR_MARKDOWN)),
            "json.svg" => Some(SVG_JSON(COLOR_JSON)),
            "lock.svg" => Some(SVG_LOCK(COLOR_LOCK)),
            "git.svg" => Some(SVG_GIT_BRANCH(COLOR_GIT)),
            "shell.svg" => Some(SVG_SHELL(COLOR_SHELL)),
            "ts_js.svg" => Some(SVG_TS_JS(COLOR_TS_JS)),
            "python.svg" => Some(SVG_PYTHON(COLOR_PYTHON)),
            "go.svg" => Some(SVG_GO(COLOR_GO)),
            "c_cpp.svg" => Some(SVG_C_CPP(COLOR_C_CPP)),
            "yaml.svg" => Some(SVG_YAML(COLOR_YAML)),
            "license.svg" => Some(SVG_LICENSE(COLOR_LICENSE)),
            "file_default.svg" => Some(SVG_FILE_DEFAULT(COLOR_DEFAULT_FILE)),
            "chevron_right.svg" => Some(SVG_CHEVRON_RIGHT(COLOR_DEFAULT_FILE)),
            "chevron_down.svg" => Some(SVG_CHEVRON_DOWN(COLOR_DEFAULT_FILE)),
            "close.svg" => Some(SVG_CLOSE(COLOR_DEFAULT_FILE)),
            "search.svg" => Some(SVG_SEARCH(COLOR_DEFAULT_FILE)),
            "cat_paw.svg" => Some(SVG_CAT_PAW(COLOR_CAT)),
            _ => None,
        };
        Ok(svg.map(|s| std::borrow::Cow::Owned(s.into_bytes())))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(vec![])
    }
}

/// Render a file icon based on file path, using the registered `MeowAssets`
/// asset source (via `Img` with an `Embedded` resource path).
pub fn file_icon(path: &std::path::Path, size: f32) -> impl IntoElement {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    let asset = match name {
        "Cargo.toml" => "toml.svg",
        "Cargo.lock" => "lock.svg",
        n if n.starts_with("LICENSE") => "license.svg",
        ".gitignore" => "git.svg",
        n if n.starts_with(".git") => "git.svg",
        _ => match ext {
            "rs" => "rust.svg",
            "toml" => "toml.svg",
            "md" | "markdown" => "markdown.svg",
            "json" => "json.svg",
            "lock" => "lock.svg",
            "sh" | "bash" | "zsh" | "fish" => "shell.svg",
            "ts" | "tsx" => "ts_js.svg",
            "js" | "jsx" | "mjs" | "cjs" => "ts_js.svg",
            "py" => "python.svg",
            "go" => "go.svg",
            "c" | "cpp" | "h" | "hpp" => "c_cpp.svg",
            "yaml" | "yml" => "yaml.svg",
            _ => "file_default.svg",
        },
    };
    gpui::img(asset).w(px(size)).h(px(size))
}

/// Render a folder icon based on folder name.
pub fn folder_icon(name: &str, size: f32) -> impl IntoElement {
    let asset = match name {
        "src" => "folder_src.svg",
        "tests" => "folder_tests.svg",
        "crates" => "folder_crates.svg",
        ".git" => "folder_git.svg",
        _ => "folder.svg",
    };
    gpui::img(asset).w(px(size)).h(px(size))
}

/// Render a chevron-right icon (collapsed folder).
pub fn chevron_right(size: f32) -> impl IntoElement {
    gpui::img("chevron_right.svg").w(px(size)).h(px(size))
}

/// Render a chevron-down icon (expanded folder).
pub fn chevron_down(size: f32) -> impl IntoElement {
    gpui::img("chevron_down.svg").w(px(size)).h(px(size))
}

/// Render a close (×) icon.
pub fn close_icon(size: f32) -> impl IntoElement {
    gpui::img("close.svg").w(px(size)).h(px(size))
}

/// Render a search magnifying-glass icon.
pub fn search_icon(size: f32) -> impl IntoElement {
    gpui::img("search.svg").w(px(size)).h(px(size))
}

/// Render a cat paw logo mark.
pub fn cat_paw_icon(size: f32) -> impl IntoElement {
    gpui::img("cat_paw.svg").w(px(size)).h(px(size))
}
