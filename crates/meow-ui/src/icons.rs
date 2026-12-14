#![allow(non_snake_case)]

use gpui::{AssetSource, IntoElement, Styled, px};

/// Tokyo Night brand colors used to tint icons via `text_color`.
pub const COLOR_FOLDER: u32 = 0x7aa2f7;
pub const COLOR_RUST: u32 = 0xf7768e;
pub const COLOR_TOML: u32 = 0xe0af68;
pub const COLOR_MARKDOWN: u32 = 0x7dcfff;
pub const COLOR_JSON: u32 = 0xe0af68;
pub const COLOR_LOCK: u32 = 0x565f89;
pub const COLOR_GIT: u32 = 0xf7768e;
pub const COLOR_SHELL: u32 = 0x9ece6a;
pub const COLOR_TS_JS: u32 = 0x7aa2f7;
pub const COLOR_PYTHON: u32 = 0x9ece6a;
pub const COLOR_GO: u32 = 0x7dcfff;
pub const COLOR_C_CPP: u32 = 0x7aa2f7;
pub const COLOR_YAML: u32 = 0xbb9af7;
pub const COLOR_LICENSE: u32 = 0xe0af68;
pub const COLOR_DEFAULT_FILE: u32 = 0xa9b1d6;
pub const COLOR_CAT: u32 = 0xbb9af7;

/// Build a color-tintable SVG string at runtime.
/// Uses `fill="currentColor"` so color is controlled by `text_color`.
macro_rules! svg {
    ($viewbox:expr, $paths:expr) => {{
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"{}\" fill=\"currentColor\"><path d=\"{}\"/></svg>",
            $viewbox, $paths
        )
    }};
}

#[derive(Default)]
pub struct MeowAssets;

impl AssetSource for MeowAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let svg: Option<String> = match path {
            "icons/folder.svg" => Some(svg!(
                "0 0 16 16",
                "M3 3h7a1 1 0 0 1 1 1v2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM3 2V1a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1v1H3z"
            )),
            "icons/folder_open.svg" => Some(svg!(
                "0 0 16 16",
                "M3 3h10v1H3zM1 7v6a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V7a1 1 0 0 0-1-1H2a1 1 0 0 0-1 1zM13 3V2a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1v1H1z"
            )),
            "icons/rust.svg" => Some(svg!(
                "0 0 16 16",
                "M8 2C4.7 2 2 4.7 2 8s2.7 6 6 6 6-2.7 6-6-2.7-6-6-6.zm0 10c-2.2 0-4-1.8-4-4s1.8-4 4-4 4 1.8 4 4-1.8 4-4 4z"
            )),
            "icons/toml.svg" => Some(svg!("0 0 16 16", "M4 4h8v8H4.zM6 6h4v4H6z")),
            "icons/markdown.svg" => Some(svg!(
                "0 0 16 16",
                "M4 2L8 14L12 2H4.zM8 6L4 10H12L8 6.zM8 8L4 12H12L8 8z"
            )),
            "icons/json.svg" => Some(svg!("0 0 16 16", "M2 2h12v12H2.zM4 4l4 4 4-4M4 12l4-4 4 4")),
            "icons/lock.svg" => Some(svg!(
                "0 0 16 16",
                "M8 2a6 6 0 0 0-6 6v4a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V8a6 6 0 0 0-6-6.zm0 2a4 4 0 0 1 4 4v4a2 2 0 0 0-2-2H8V8a4 4 0 0 1 4-4z"
            )),
            "icons/git.svg" => Some(svg!(
                "0 0 16 16",
                "M4 6c0-1.1.9-2 2-2h4c1.1 0 2 .9 2 2s-.9 2-2 2H6c-1.1 0-2-.9-2-2.zm4 2c0-1.1.9-2 2-2s2 .9 2 2-.9 2-2 2-2-.9-2-2.zm0 4c0-1.1.9-2 2-2s2 .9 2 2-.9 2-2 2-2-.9-2-2z"
            )),
            "icons/shell.svg" => Some(svg!(
                "0 0 16 16",
                "M2 10h2c.6 0 1-.4 1-1s-.4-1-1-1H2c-.6 0-1 .4-1 1s.4 1 1 1.zm12-2h-2c-.6 0-1 .4-1 1s.4 1 1 1h2c.6 0 1-.4 1-1s-.4-1-1-1.zM8 8h-2c-.6 0-1 .4-1 1s.4 1 1 1h2c.6 0 1-.4 1-1s-.4-1-1-1.zM14 6h-2c-.6 0-1 .4-1 1s.4 1 1 1h2c.6 0 1-.4 1-1s-.4-1-1-1z"
            )),
            "icons/ts_js.svg" => Some(svg!("0 0 16 16", "M4 2h8v4H4.zM2 6h12v8H2.zM8 10l4 4 4-4")),
            "icons/python.svg" => Some(svg!(
                "0 0 16 16",
                "M8 2C4.7 2 2 4.7 2 8c0 2.2 1.8 4 4 4s4-1.8 4-4c0-3.3-2.7-6-6-6.zM8 10c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2z"
            )),
            "icons/go.svg" => Some(svg!(
                "0 0 16 16",
                "M8 2C4.7 2 2 4.7 2 8s2.7 6 6 6 6-2.7 6-6-2.7-6-6-6.zm0 10c-2.2 0-4-1.8-4-4s1.8-4 4-4 4 1.8 4 4-1.8 4-4 4z"
            )),
            "icons/c_cpp.svg" => Some(svg!(
                "0 0 16 16",
                "M8 2C4.7 2 2 4.7 2 8c0 3.3 2.7 6 6 6s6-2.7 6-6-2.7-6-6-6.zM8 10c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2z"
            )),
            "icons/yaml.svg" => Some(svg!("0 0 16 16", "M4 2h8v12H4.zM6 6l4 4 4-4M6 10l4 4 4-4")),
            "icons/license.svg" => Some(svg!(
                "0 0 16 16",
                "M8 2C4.7 2 2 4.7 2 8s2.7 6 6 6 6-2.7 6-6-2.7-6-6-6.zM8 10c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2z"
            )),
            "icons/file_default.svg" => Some(svg!("0 0 16 16", "M2 2h12v12H2.zM8 8l4 4-4 4")),
            "icons/chevron_right.svg" => Some(svg!("0 0 10 10", "M2 2l3 3-3 3")),
            "icons/chevron_down.svg" => Some(svg!("0 0 10 10", "M2 2l3 3 3-3")),
            "icons/close.svg" => Some(svg!("0 0 10 10", "M2 2l6 6M8 2L2 8")),
            "icons/search.svg" => Some(svg!(
                "0 0 10 10",
                "M8 8a3 3 0 1 1 0-6 3 3 0 0 1 0 6.zm0-2a1 1 0 1 0 0-2 1 1 0 0 0 0 2z"
            )),
            "icons/cat_paw.svg" => Some(svg!(
                "0 0 14 14",
                "M2 2c1.1 0 2 .9 2 2s-.9 2-2 2-2-.9-2-2 .9-2 2-2.zm6 0c1.1 0 2 .9 2 2s-.9 2-2 2-2-.9-2-2 .9-2 2-2.zm-3 6c1.1 0 2 .9 2 2s-.9 2-2 2-2-.9-2-2 .9-2 2-2z"
            )),
            _ => None,
        };
        Ok(svg.map(|s| std::borrow::Cow::Owned(s.into_bytes())))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(vec![])
    }
}

/// Icon kind enum — every variant must resolve to a valid SVG in `MeowAssets`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Folder,
    FolderOpen,
    Rust,
    Toml,
    Markdown,
    Json,
    Lock,
    Git,
    Shell,
    TsJs,
    Python,
    Go,
    CCpp,
    Yaml,
    License,
    DefaultFile,
    ChevronRight,
    ChevronDown,
    Close,
    Search,
    CatPaw,
}

/// Render an SVG icon using `gpui::svg()` with explicit sizing and tint color.
pub fn icon(icon_kind: IconKind, size: f32, color: u32) -> impl IntoElement {
    let asset = match icon_kind {
        IconKind::Folder => "icons/folder.svg",
        IconKind::FolderOpen => "icons/folder_open.svg",
        IconKind::Rust => "icons/rust.svg",
        IconKind::Toml => "icons/toml.svg",
        IconKind::Markdown => "icons/markdown.svg",
        IconKind::Json => "icons/json.svg",
        IconKind::Lock => "icons/lock.svg",
        IconKind::Git => "icons/git.svg",
        IconKind::Shell => "icons/shell.svg",
        IconKind::TsJs => "icons/ts_js.svg",
        IconKind::Python => "icons/python.svg",
        IconKind::Go => "icons/go.svg",
        IconKind::CCpp => "icons/c_cpp.svg",
        IconKind::Yaml => "icons/yaml.svg",
        IconKind::License => "icons/license.svg",
        IconKind::DefaultFile => "icons/file_default.svg",
        IconKind::ChevronRight => "icons/chevron_right.svg",
        IconKind::ChevronDown => "icons/chevron_down.svg",
        IconKind::Close => "icons/close.svg",
        IconKind::Search => "icons/search.svg",
        IconKind::CatPaw => "icons/cat_paw.svg",
    };
    gpui::svg()
        .path(asset)
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

/// Render a file icon based on file path, tinted with the file-type color.
pub fn file_icon(path: &std::path::Path, size: f32) -> impl IntoElement {
    let (kind, color) = file_icon_kind_color(path);
    icon(kind, size, color)
}

/// Render a folder icon based on folder name.
pub fn folder_icon(_name: &str, size: f32) -> impl IntoElement {
    icon(IconKind::Folder, size, COLOR_FOLDER)
}

/// Determine the `(IconKind, color)` for a file path.
fn file_icon_kind_color(path: &std::path::Path) -> (IconKind, u32) {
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
            "md" | "markdown" => (IconKind::Markdown, COLOR_MARKDOWN),
            "json" => (IconKind::Json, COLOR_JSON),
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

pub fn chevron_right(size: f32) -> impl IntoElement {
    icon(IconKind::ChevronRight, size, COLOR_DEFAULT_FILE)
}
pub fn chevron_down(size: f32) -> impl IntoElement {
    icon(IconKind::ChevronDown, size, COLOR_DEFAULT_FILE)
}
pub fn close_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Close, size, COLOR_DEFAULT_FILE)
}
pub fn search_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Search, size, COLOR_DEFAULT_FILE)
}
pub fn cat_paw_icon(size: f32) -> impl IntoElement {
    icon(IconKind::CatPaw, size, COLOR_CAT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_kind_resolves() {
        let assets = MeowAssets::default();
        let variants: Vec<(&str, IconKind)> = vec![
            ("icons/folder.svg", IconKind::Folder),
            ("icons/folder_open.svg", IconKind::FolderOpen),
            ("icons/rust.svg", IconKind::Rust),
            ("icons/toml.svg", IconKind::Toml),
            ("icons/markdown.svg", IconKind::Markdown),
            ("icons/json.svg", IconKind::Json),
            ("icons/lock.svg", IconKind::Lock),
            ("icons/git.svg", IconKind::Git),
            ("icons/shell.svg", IconKind::Shell),
            ("icons/ts_js.svg", IconKind::TsJs),
            ("icons/python.svg", IconKind::Python),
            ("icons/go.svg", IconKind::Go),
            ("icons/c_cpp.svg", IconKind::CCpp),
            ("icons/yaml.svg", IconKind::Yaml),
            ("icons/license.svg", IconKind::License),
            ("icons/file_default.svg", IconKind::DefaultFile),
            ("icons/chevron_right.svg", IconKind::ChevronRight),
            ("icons/chevron_down.svg", IconKind::ChevronDown),
            ("icons/close.svg", IconKind::Close),
            ("icons/search.svg", IconKind::Search),
            ("icons/cat_paw.svg", IconKind::CatPaw),
        ];
        for (path, kind) in variants {
            let result = assets.load(path).unwrap();
            assert!(
                result.is_some(),
                "IconKind {:?} at path {:?} returned None",
                kind,
                path
            );
            let bytes = result.unwrap();
            let s = std::str::from_utf8(&bytes).unwrap();
            assert!(
                s.starts_with("<svg"),
                "IconKind {:?} at path {:?} does not start with <svg: {:?}",
                kind,
                path,
                s
            );
        }
    }
}
