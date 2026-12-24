use crate::theme::Theme;
use gpui::{Styled, Svg, px};

/// Folder icon geometry — sleek modern minimal rounded folder outline
/// (closed = clean notched tab; open = angled front flap), hollow stroke-only,
/// viewBox="0 0 24 24", stroke="#000000", stroke-width="2".
/// Every semantic folder reuses these two shapes, tinted by its semantic color,
/// so the Explorer tree reads as one cohesive family.
macro_rules! folder {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Closed folder: crisp Lucide-style notched tab, full 16px height on 24×24 grid.
pub const FOLDER_CLOSED_SVG: &str = folder!(
    "<path d=\"M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z\"/>"
);

/// Open folder: crisp angled front flap, unmistakable open state.
pub const FOLDER_OPEN_SVG: &str = folder!(
    "<path d=\"m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2\"/>"
);

// -----------------------------------------------------------------------------
// Semantic folder colors (hex RGB u32). Closed uses the surface tone; open uses
// the same hue lifted toward the Meow Mint accent so opened folders pop.
// -----------------------------------------------------------------------------

pub const FOLDER_DEFAULT_CLOSED: u32 = 0x7E8AA2;
pub const FOLDER_DEFAULT_OPEN: u32 = 0xA6F0C6;

pub const FOLDER_SRC_CLOSED: u32 = 0xA6F0C6;
pub const FOLDER_SRC_OPEN: u32 = 0xA6F0C6;

pub const FOLDER_APP_CLOSED: u32 = 0x4ADE80;
pub const FOLDER_APP_OPEN: u32 = 0x4ADE80;

pub const FOLDER_UI_CLOSED: u32 = 0x67E8F9;
pub const FOLDER_UI_OPEN: u32 = 0x67E8F9;

pub const FOLDER_PAGES_CLOSED: u32 = 0x7DD3FC;
pub const FOLDER_PAGES_OPEN: u32 = 0x7DD3FC;

pub const FOLDER_API_CLOSED: u32 = 0x60A5FA;
pub const FOLDER_API_OPEN: u32 = 0x60A5FA;

pub const FOLDER_DB_CLOSED: u32 = 0x5EEAD4;
pub const FOLDER_DB_OPEN: u32 = 0x5EEAD4;

pub const FOLDER_TESTS_CLOSED: u32 = 0xC4B5FD;
pub const FOLDER_TESTS_OPEN: u32 = 0xC4B5FD;

pub const FOLDER_DOCS_CLOSED: u32 = 0x7DD3FC;
pub const FOLDER_DOCS_OPEN: u32 = 0x7DD3FC;

pub const FOLDER_ASSETS_CLOSED: u32 = 0xF9A8D4;
pub const FOLDER_ASSETS_OPEN: u32 = 0xF9A8D4;

pub const FOLDER_STYLES_CLOSED: u32 = 0xF472B6;
pub const FOLDER_STYLES_OPEN: u32 = 0xF472B6;

pub const FOLDER_CONFIG_CLOSED: u32 = 0xFBBF24;
pub const FOLDER_CONFIG_OPEN: u32 = 0xFBBF24;

pub const FOLDER_UTILS_CLOSED: u32 = 0xA78BFA;
pub const FOLDER_UTILS_OPEN: u32 = 0xA78BFA;

pub const FOLDER_BUILD_CLOSED: u32 = 0x525C70;
pub const FOLDER_BUILD_OPEN: u32 = 0x525C70;

// -----------------------------------------------------------------------------
// Folder spec + render.
// -----------------------------------------------------------------------------

/// Which folder variant to render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderVariant {
    Default,
    Src,
    App,
    Ui,
    Pages,
    Api,
    Db,
    Tests,
    Docs,
    Assets,
    Styles,
    Config,
    Utils,
    Build,
}

/// Resolve the semantic folder variant + closed/open color from a folder name.
pub fn resolve_folder_variant(name: &str) -> (FolderVariant, u32, u32) {
    let n = name.to_lowercase();
    let (variant, closed, open) = match n.as_str() {
        "src" | "crates" | "lib" | "pkg" | "internal" => {
            (FolderVariant::Src, FOLDER_SRC_CLOSED, FOLDER_SRC_OPEN)
        }
        "app" | "cmd" | "bin" | "scripts" => {
            (FolderVariant::App, FOLDER_APP_CLOSED, FOLDER_APP_OPEN)
        }
        "components" | "ui" | "views" | "widgets" | "layouts" => {
            (FolderVariant::Ui, FOLDER_UI_CLOSED, FOLDER_UI_OPEN)
        }
        "pages" | "routes" | "router" => {
            (FolderVariant::Pages, FOLDER_PAGES_CLOSED, FOLDER_PAGES_OPEN)
        }
        "api" | "server" | "backend" | "services" | "handlers" => {
            (FolderVariant::Api, FOLDER_API_CLOSED, FOLDER_API_OPEN)
        }
        "db" | "database" | "prisma" | "migrations" | "sql" | "schema" => {
            (FolderVariant::Db, FOLDER_DB_CLOSED, FOLDER_DB_OPEN)
        }
        "tests" | "test" | "__tests__" | "spec" | "e2e" | "benches" => {
            (FolderVariant::Tests, FOLDER_TESTS_CLOSED, FOLDER_TESTS_OPEN)
        }
        "docs" | "doc" | "documentation" | "guides" => {
            (FolderVariant::Docs, FOLDER_DOCS_CLOSED, FOLDER_DOCS_OPEN)
        }
        "assets" | "images" | "img" | "icons" | "media" | "public" | "static" => (
            FolderVariant::Assets,
            FOLDER_ASSETS_CLOSED,
            FOLDER_ASSETS_OPEN,
        ),
        "styles" | "css" | "themes" | "theme" => (
            FolderVariant::Styles,
            FOLDER_STYLES_CLOSED,
            FOLDER_STYLES_OPEN,
        ),
        "config" | ".config" | ".meow" | ".vscode" | ".idea" | ".agents" | ".github" => (
            FolderVariant::Config,
            FOLDER_CONFIG_CLOSED,
            FOLDER_CONFIG_OPEN,
        ),
        "hooks" | "utils" | "helpers" | "shared" | "common" | "types" => {
            (FolderVariant::Utils, FOLDER_UTILS_CLOSED, FOLDER_UTILS_OPEN)
        }
        "target" | "dist" | "build" | "out" | "node_modules" | ".git" | "vendor" | "tmp"
        | "tmp_qa" => (FolderVariant::Build, FOLDER_BUILD_CLOSED, FOLDER_BUILD_OPEN),
        _ => (
            FolderVariant::Default,
            FOLDER_DEFAULT_CLOSED,
            FOLDER_DEFAULT_OPEN,
        ),
    };
    (variant, closed, open)
}

/// Returns the asset path key for a folder variant (resolved by `MeowAssets`).
pub fn folder_svg_path(is_open: bool) -> &'static str {
    if is_open {
        "icons/folder_open.svg"
    } else {
        "icons/folder.svg"
    }
}

/// Render a folder icon: closed or open variant, tinted by semantic color.
/// When `selected` is true (Mint pill row), the icon overrides to dark ink
/// (`theme.accent_fg()`) for crisp contrast.
pub fn render_folder_icon(
    path: &'static str,
    size_px: f32,
    color: u32,
    selected: bool,
    theme: &Theme,
) -> Svg {
    let color = if selected { theme.accent_fg() } else { color };
    gpui::svg()
        .path(path)
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_svgs_are_hollow_stroke_only() {
        for svg in [FOLDER_CLOSED_SVG, FOLDER_OPEN_SVG] {
            assert!(svg.contains("fill=\"none\""), "{svg}");
            assert!(svg.contains("stroke=\"#000000\""), "{svg}");
            assert!(!svg.contains("<text"), "{svg}");
            assert!(svg.contains("viewBox=\"0 0 24 24\""), "{svg}");
        }
    }

    #[test]
    fn known_folders_resolve_to_semantic_colors() {
        let (_v, c, o) = resolve_folder_variant("src");
        assert_eq!((c, o), (0xA6F0C6, 0xA6F0C6));
        let (_v, c, o) = resolve_folder_variant("target");
        assert_eq!((c, o), (0x525C70, 0x525C70));
        let (_v, c, o) = resolve_folder_variant("prisma");
        assert_eq!((c, o), (0x5EEAD4, 0x5EEAD4));
        let (_v, c, o) = resolve_folder_variant("weird_name");
        assert_eq!((c, o), (0x7E8AA2, 0xA6F0C6));
    }
}
