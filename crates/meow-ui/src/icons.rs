use gpui::{IntoElement, Styled, Svg, px};

pub use crate::icon_assets::MeowAssets;

/// Tokyo Night brand colors used to tint icons via `text_color`.
pub const COLOR_FOLDER: u32 = 0x7aa2f7;
pub const COLOR_RUST: u32 = 0xf7768e;
pub const COLOR_TOML: u32 = 0xe0af68;
pub const COLOR_MARKDOWN: u32 = 0x7dcfff;
pub const COLOR_JSON: u32 = 0xe0af68;
pub const COLOR_HTML: u32 = 0xe07a5f;
pub const COLOR_CSS: u32 = 0x56b6c2;
pub const COLOR_IMAGE: u32 = 0x9ece6a;
pub const COLOR_PDF: u32 = 0xbb9af7;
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
pub const COLOR_RAIL: u32 = 0x565f89;

/// Icon kind enum — every variant must resolve to a valid SVG in `MeowAssets`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Folder,
    FolderOpen,
    Rust,
    Toml,
    Markdown,
    Json,
    Html,
    Css,
    Image,
    Pdf,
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
    FileSearch,
    CatPaw,
    CatLogo,
    BookOpen,
    Plus,
    Power,
    Code,
    Gear,
}

/// Render an SVG icon using `gpui::svg()` with explicit sizing and tint color.
pub fn icon(icon_kind: IconKind, size: f32, color: u32) -> Svg {
    let asset = match icon_kind {
        IconKind::Folder => "icons/folder.svg",
        IconKind::FolderOpen => "icons/folder_open.svg",
        IconKind::Rust => "icons/rust.svg",
        IconKind::Toml => "icons/toml.svg",
        IconKind::Markdown => "icons/markdown.svg",
        IconKind::Json => "icons/json.svg",
        IconKind::Html => "icons/html.svg",
        IconKind::Css => "icons/css.svg",
        IconKind::Image => "icons/image.svg",
        IconKind::Pdf => "icons/pdf.svg",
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
        IconKind::FileSearch => "icons/file_search.svg",
        IconKind::CatPaw => "icons/cat_paw.svg",
        IconKind::CatLogo => "icons/cat_logo.svg",
        IconKind::BookOpen => "icons/book_open.svg",
        IconKind::Plus => "icons/plus.svg",
        IconKind::Power => "icons/power.svg",
        IconKind::Code => "icons/code.svg",
        IconKind::Gear => "icons/gear.svg",
    };
    gpui::svg()
        .path(asset)
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

/// Render a file icon based on file path, tinted with the file-type color.
pub fn file_icon(path: &std::path::Path, size: f32) -> Svg {
    let (kind, color) = file_icon_kind_color(path);
    icon(kind, size, color)
}

/// Render a folder icon based on folder name.
pub fn folder_icon(_name: &str, size: f32) -> Svg {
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
            "html" => (IconKind::Html, COLOR_HTML),
            "css" => (IconKind::Css, COLOR_CSS),
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "bmp" | "ico" => {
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

pub fn file_search_icon(size: f32) -> impl IntoElement {
    icon(IconKind::FileSearch, size, COLOR_DEFAULT_FILE)
}
pub fn cat_paw_icon(size: f32) -> impl IntoElement {
    icon(IconKind::CatPaw, size, COLOR_CAT)
}

pub fn book_open_icon(size: f32) -> impl IntoElement {
    icon(IconKind::BookOpen, size, COLOR_DEFAULT_FILE)
}

pub fn plus_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Plus, size, COLOR_DEFAULT_FILE)
}

pub fn cat_logo(size: f32) -> impl IntoElement {
    icon(IconKind::CatLogo, size, 0x7aa2f7)
}

pub fn live_grep_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Search, size, COLOR_DEFAULT_FILE)
}

pub fn new_file_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Plus, size, COLOR_DEFAULT_FILE)
}

pub fn tutor_icon(size: f32) -> impl IntoElement {
    icon(IconKind::BookOpen, size, COLOR_DEFAULT_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::AssetSource;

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
            ("icons/html.svg", IconKind::Html),
            ("icons/css.svg", IconKind::Css),
            ("icons/image.svg", IconKind::Image),
            ("icons/pdf.svg", IconKind::Pdf),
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
            ("icons/cat_logo.svg", IconKind::CatLogo),
            ("icons/book_open.svg", IconKind::BookOpen),
            ("icons/plus.svg", IconKind::Plus),
            ("icons/power.svg", IconKind::Power),
            ("icons/code.svg", IconKind::Code),
            ("icons/gear.svg", IconKind::Gear),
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
