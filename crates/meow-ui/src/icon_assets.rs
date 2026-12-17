/// Build a color-tintable SVG string at runtime.
/// Uses `stroke="currentColor"` so color is controlled by `text_color`.
macro_rules! svg {
    ($viewbox:expr, $paths:expr) => {{
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
            $viewbox, $paths
        )
    }};
}

/// Macro for paths that are explicitly filled (geometric solid shapes).
macro_rules! svg_fill {
    ($viewbox:expr, $paths:expr) => {{
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"currentColor\">{}</svg>",
            $viewbox, $paths
        )
    }};
}

use gpui::AssetSource;
use std::path::Path;

/// The application's asset source, providing inline SVG icons and filesystem
/// image loading.
///
/// Inline icons are embedded as strings (color-tintable via `currentColor`).
/// Filesystem image paths (PNG/JPEG/SVG/etc.) are loaded from disk: SVG files
/// are rasterized to PNG via `resvg`/`tiny-skia` so `gpui::img()` can render
/// them without a custom `AssetSource` for arbitrary workspace paths.
#[derive(Default)]
pub struct MeowAssets;

impl AssetSource for MeowAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        // Inline icons first.
        if let Some(svg) = inline_icon(path) {
            return Ok(Some(std::borrow::Cow::Owned(svg.into_bytes())));
        }

        // Filesystem images: raster images are returned as-is; SVGs are
        // rasterized to PNG so gpui::img() can decode them.
        let p = Path::new(path);
        if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            match ext.as_str() {
                "svg" => {
                    if let Some(png) = rasterize_svg_to_png(p) {
                        return Ok(Some(std::borrow::Cow::Owned(png)));
                    }
                }
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "tiff" | "avif" => {
                    if let Ok(bytes) = std::fs::read(p) {
                        return Ok(Some(std::borrow::Cow::Owned(bytes)));
                    }
                }
                _ => {}
            }
        }

        Ok(None)
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(vec![])
    }
}

/// Inline SVG icon lookup by asset path.
fn inline_icon(path: &str) -> Option<String> {
    match path {
        // ---------- UI / Rail icons ----------
        "icons/folder.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M3 7v6a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/><path d=\"M3 13h18\"/><path d=\"M3 5h9\"/>"
        )),
        "icons/folder_open.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M3 7v6a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/><path d=\"M10 13h8a1 1 0 0 0 .707-.293l4.585-4.585a1 1 0 0 0 0-1.414L16.585 5H10\"/><path d=\"M3 5h9\"/>"
        )),
        "icons/chevron_right.svg" => Some(svg!("0 0 24 24", "<path d=\"M9 18l6-6-6-6\"/>")),
        "icons/chevron_down.svg" => Some(svg!("0 0 24 24", "<path d=\"M18 9l-6 6-6-6\"/>")),
        "icons/close.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M6 6l12 12\"/><path d=\"M18 6l-12 12\"/>"
        )),
        "icons/search.svg" => Some(svg!(
            "0 0 24 24",
            "<circle cx=\"11\" cy=\"11\" r=\"8\"/><path d=\"m21 21-4.3-4.3\"/>"
        )),
        "icons/file_search.svg" => Some(svg!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"3\" width=\"14\" height=\"14\" rx=\"2\" ry=\"2\"/><circle cx=\"11\" cy=\"11\" r=\"4\"/><path d=\"m18 18-3-3\"/>"
        )),
        // ---------- Home / rail icons ----------
        "icons/cat_paw.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<circle cx=\"12\" cy=\"12\" r=\"8\"/><circle cx=\"7\" cy=\"6\" r=\"2\"/><circle cx=\"17\" cy=\"6\" r=\"2\"/><circle cx=\"12\" cy=\"18\" r=\"2\"/>"
        )),
        "icons/cat_logo.svg" => Some(svg!(
            "0 0 140 130",
            "<path d=\"M20 47 L20 13 L49 34 Q70 23 91 34 L120 13 L120 47 Q136 65 126 88 Q116 112 70 112 Q24 112 14 88 Q4 65 20 47Z\" stroke=\"#A6F0C6\" stroke-width=\"6\" stroke-linejoin=\"round\" fill=\"none\"/><path d=\"M55 58 L72 73 L55 88\" stroke=\"#F1F4F8\" stroke-width=\"6\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\"/><path d=\"M82 88 L101 58\" stroke=\"#A6F0C6\" stroke-width=\"6\" stroke-linecap=\"round\" fill=\"none\"/>"
        )),
        "icons/book_open.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z\"/><path d=\"M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z\"/>"
        )),
        "icons/plus.svg" => Some(svg!("0 0 24 24", "<path d=\"M12 5v14M5 12h14\"/>")),
        "icons/power.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M3 12a9 9 0 0 1 9-9c.964 0 1.869.177 2.707.505L18 10.707A9 9 0 0 1 12 19a9 9 0 0 1-9-7\"/><path d=\"M12 18h.01\"/>"
        )),
        "icons/code.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M18 10l-5-5-5 5\"/><polyline points=\"6 12 18 12\"/><path d=\"M6 15l5 5 5-5\"/>"
        )),
        "icons/gear.svg" => Some(svg!(
            "0 0 24 24",
            "<circle cx=\"12\" cy=\"12\" r=\"3\"/><path d=\"M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06-.06a1.65 1.65 0 0 0-.33 1.82 1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z\"/>"
        )),
        // Delegate file-type & folder duotone icons to icon_assets_files.
        _ if path.starts_with("icons/") => crate::icon_assets_files::inline_file_icon(path),
        _ => None,
    }
}

/// Rasterize an SVG file to PNG bytes using `usvg` + `resvg`'s `tiny_skia`.
///
/// Returns `None` if the file can't be read or rasterized.
fn rasterize_svg_to_png(path: &Path) -> Option<Vec<u8>> {
    let svg_data = std::fs::read(path).ok()?;
    let tree = usvg::Tree::from_data(&svg_data, &usvg::Options::default()).ok()?;
    let size = tree.size();
    let w = size.width() as u32;
    let h = size.height() as u32;
    if w == 0 || h == 0 {
        return None;
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    {
        let mut pixmap_mut = pixmap.as_mut();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::default(),
            &mut pixmap_mut,
        );
    }
    let png_data = pixmap.encode_png().ok()?;
    Some(png_data)
}
