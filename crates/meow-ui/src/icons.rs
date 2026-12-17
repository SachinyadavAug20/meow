use gpui::{IntoElement, Styled, Svg, px};

pub use crate::icon_assets::MeowAssets;

/// Meow Midnight brand colors used to tint icons via `text_color`.
/// One hue (mint #A6F0C6), shifted only in lightness; file-type colors are
/// semantic and drawn from the physical world of code.
pub const COLOR_FOLDER: u32 = 0x6E9EF5; // blue folder
pub const COLOR_RUST: u32 = 0xE08A64; // warm Rust terracotta
pub const COLOR_TOML: u32 = 0xF59E0B; // amber
pub const COLOR_MARKDOWN: u32 = 0x60A5FA; // sky blue
pub const COLOR_JSON: u32 = 0xF5C26B; // warm yellow
pub const COLOR_HTML: u32 = 0xF87171; // soft coral
pub const COLOR_CSS: u32 = 0x22D3EE; // cyan
pub const COLOR_IMAGE: u32 = 0xC084FC; // lavender
pub const COLOR_SVG: u32 = 0xFACC15; // gold
pub const COLOR_BINARY: u32 = 0x8993A5; // muted slate (microchip)
pub const COLOR_PDF: u32 = 0xF87171; // soft coral
pub const COLOR_LOCK: u32 = 0x8993A5; // muted slate
pub const COLOR_GIT: u32 = 0xF87171; // soft coral
pub const COLOR_SHELL: u32 = 0x4ADE80; // emerald
pub const COLOR_TS_JS: u32 = 0x3B82F6; // TS blue
pub const COLOR_PYTHON: u32 = 0xFBBF24; // python yellow/amber
pub const COLOR_GO: u32 = 0x60A5FA; // sky blue
pub const COLOR_C_CPP: u32 = 0x3B82F6; // blue
pub const COLOR_YAML: u32 = 0xF5C26B; // warm gold
pub const COLOR_LICENSE: u32 = 0xEAB308; // soft amber
pub const COLOR_DEFAULT_FILE: u32 = 0xC7CED6; // slate
pub const COLOR_CAT: u32 = 0xA6F0C6; // mint brand
pub const COLOR_RAIL: u32 = 0x6C7689; // muted slate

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
    Svg,
    Binary,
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
///
/// Icons are rendered at `size(px(15.0))` (or `16.0` in rail/tabs),
/// `flex_shrink_0()`, vertically centered with `items_center()`, and separated
/// from text by `gap(px(8.0))` — the optical alignment rule.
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
        IconKind::Svg => "icons/svg.svg",
        IconKind::Binary => "icons/binary.svg",
        IconKind::Pdf => "icons/pdf.svg",
        IconKind::Lock => "icons/lock.svg",
        IconKind::Git => "icons/git.svg",
        IconKind::Shell => "icons/sh.svg",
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
    let (kind, color) = crate::icon_kind_color::file_icon_kind_color(path);
    icon(kind, size, color)
}

/// Render a folder icon based on folder name.
pub fn folder_icon(_name: &str, size: f32) -> Svg {
    icon(IconKind::Folder, size, COLOR_FOLDER)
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
    icon(IconKind::CatLogo, size, 0xA6F0C6)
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

pub fn svg_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Svg, size, COLOR_SVG)
}

pub fn binary_icon(size: f32) -> impl IntoElement {
    icon(IconKind::Binary, size, COLOR_BINARY)
}

/// Guard against the GPUI solid-square bug: no file icon SVG may combine a
/// full-frame filled `<rect` (which GPUI paints solid via `text_color`) with
/// inner shapes on top — that collapses to a solid colored square.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_file_icon_has_filled_rect_with_inner_elements() {
        let svg = crate::icon_assets_files::inline_file_icon("icons/rust.svg").unwrap();
        assert!(!svg.contains(r#"<rect fill="currentColor""#));
        assert!(svg.contains(r#"fill="none""#));
        assert!(svg.contains(r#"stroke="currentColor""#));
    }

    #[test]
    fn all_file_icons_are_hollow_stroke_only() {
        for path in [
            "icons/folder.svg",
            "icons/folder_open.svg",
            "icons/rust.svg",
            "icons/toml.svg",
            "icons/markdown.svg",
            "icons/json.svg",
            "icons/image.svg",
            "icons/svg.svg",
            "icons/git.svg",
            "icons/sh.svg",
            "icons/lock.svg",
            "icons/license.svg",
            "icons/html.svg",
            "icons/css.svg",
            "icons/pdf.svg",
            "icons/binary.svg",
            "icons/file_default.svg",
        ] {
            let svg = crate::icon_assets_files::inline_file_icon(path).unwrap();
            // Every icon must be hollow stroke-only: fill="none" on the root.
            assert!(
                svg.contains(r#"fill="none""#),
                "{path} must use fill=\"none\""
            );
            assert!(
                svg.contains(r#"stroke="currentColor""#),
                "{path} must use stroke=\"currentColor\""
            );
            // No full-frame filled rect behind inner shapes (the solid-square bug).
            assert!(
                !svg.contains(r#"<rect fill="currentColor""#),
                "{path} must not have a filled rect behind inner shapes"
            );
        }
    }
}
