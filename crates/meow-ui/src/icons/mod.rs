//! Modular file & folder icon system for Meow Editor.
//!
//! Every icon is a minimal geometric SVG: viewBox="0 0 24 24",
//! fill="none", stroke="#000000", stroke-width="2", round caps/joins,
//! coordinates inside [2.5, 21.5], zero `<text>`, zero filled
//! background boxes. Filled brand silhouettes use fill="#000000".
//! Color is applied via GPUI `text_color` (tints the opaque alpha mask).
//!
//! Public entrypoints:
//!   - resolve_file_icon(name) -> FileIconSpec
//!   - resolve_folder_icon(name, is_open) -> FolderIconSpec
//!   - render_file_icon(name, size_px, selected, theme) -> impl IntoElement
//!   - render_folder_icon(name, is_open, size_px, selected, theme) -> IntoElement
//!   - chrome icons + cat_logo (verbatim brand mark).

pub mod assets;
pub mod chrome;
pub mod chrome_svg;
pub mod extension_match;
pub mod guard_tests;
pub mod matchers;
pub mod registry;
pub mod svg_code;
pub mod svg_code_glyphs;
pub mod svg_files_ops;
pub mod svg_files_ops_glyphs;
pub mod svg_folders;
pub mod svg_web_data;
pub mod svg_web_data_glyphs;
pub mod tests;

// Re-export the concrete SVG modules under short, stable names.
pub use svg_code as code;
pub use svg_files_ops as files_ops;
pub use svg_folders as folders;
pub use svg_web_data as web_data;

use crate::theme::Theme;
use gpui::{Rgba, Styled, px};

// -----------------------------------------------------------------------------
// Public types.
// -----------------------------------------------------------------------------

/// A resolved file icon: an asset path key (resolved by `MeowAssets` to the
/// inline SVG source) plus its semantic tint color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileIconSpec {
    pub path: &'static str,
    pub color: u32,
}

/// A resolved folder icon: closed/open SVG path keys plus semantic colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderIconSpec {
    pub path: &'static str,
    pub color: u32,
    pub closed_color: u32,
    pub open_color: u32,
    pub is_open: bool,
}

/// Generic fallback file icon (muted slate #8993A5).
pub const ICON_FILE_DEFAULT: FileIconSpec = FileIconSpec {
    path: files_ops::TXT_PATH,
    color: 0x8993A5,
};

// -----------------------------------------------------------------------------
// Resolution entrypoints (zero-allocation, deterministic).
// -----------------------------------------------------------------------------

/// Resolve a file icon spec from a path or bare name (4-tier precedence:
/// exact filename → compound/prefix → extension → generic fallback).
pub fn resolve_file_icon(name: &str) -> FileIconSpec {
    registry::resolve_file_icon(name)
}

/// Resolve a folder icon spec (closed or open variant + semantic colors).
pub fn resolve_folder_icon(name: &str, is_open: bool) -> FolderIconSpec {
    registry::resolve_folder_icon(name, is_open)
}

// -----------------------------------------------------------------------------
// Rendering entrypoints.
// -----------------------------------------------------------------------------

/// Render a file icon inline at `size_px`, tinted by its semantic color.
///
/// When `selected` the icon sits on a solid `theme.accent` fill, so it is
/// tinted with [`Theme::accent_fg`] — dark ink on bright accents, white ink
/// on deep accents — for crisp WCAG AA+ contrast in every theme.
pub fn render_file_icon(name: &str, size_px: f32, selected: bool, theme: &Theme) -> gpui::Svg {
    let spec = resolve_file_icon(name);
    let color = if selected {
        theme.accent_fg()
    } else {
        spec.color
    };
    render_svg(spec.path, size_px, color)
}

/// Render a folder icon inline at `size_px`, tinted by its semantic color.
///
/// When `selected` the icon sits on a solid `theme.accent` fill, so it is
/// tinted with [`Theme::accent_fg`].
pub fn render_folder_icon(
    name: &str,
    is_open: bool,
    size_px: f32,
    selected: bool,
    theme: &Theme,
) -> gpui::Svg {
    let spec = resolve_folder_icon(name, is_open);
    let color = if selected {
        theme.accent_fg()
    } else {
        spec.color
    };
    render_svg(spec.path, size_px, color)
}

/// Render an inline hollow-stroke SVG via `svg().path()` so GPUI's
/// `text_color` tints the opaque alpha mask without collapsing into a
/// solid square. The path is resolved by `MeowAssets` (see
/// `icons::assets`), which returns the inline SVG source for every icon path.
fn render_svg(path: &'static str, size_px: f32, color: u32) -> gpui::Svg {
    gpui::svg()
        .path(path)
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

/// Convert a u32 0xRRGGBB to a gpui Rgba (alpha = 1.0).
pub fn rgba(color: u32) -> Rgba {
    Rgba {
        r: ((color >> 16) & 0xff) as f32 / 255.0,
        g: ((color >> 8) & 0xff) as f32 / 255.0,
        b: (color & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}

// -----------------------------------------------------------------------------
// Chrome icon re-exports (UI shell: explorer, tabs, palette, rail, status bar).
// -----------------------------------------------------------------------------

pub use chrome::{
    book_open_icon, cat_paw_icon, close_icon, code_icon, collapse_all_icon, file_search_icon,
    git_branch_icon, moon_icon, outline_icon, plus_icon, power_icon, preview_icon, refresh_icon,
    search_icon, settings_icon, split_icon, sun_icon,
};
pub use chrome::{chevron_down as chevron_down_icon, chevron_right as chevron_right_icon};
pub use chrome::{chevron_down, chevron_right, chevron_up as chevron_up_icon, chevron_up};

pub use assets::MeowAssets;
pub use chrome_svg::{cat_logo, cat_logo_for_theme, cat_logo_light};
