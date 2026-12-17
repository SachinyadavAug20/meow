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
        "icons/rust.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M12 2c2.8 0 5.5 1.1 7.5 3s1.5 3 1.5 5-0.5 3.8-1.5 5-2.2 3-3.5 3-2.8-1.1-3.5-3-1-2.4-1-3.8 0.5-2.8 1.5-3.8c2-1.9 4.7-3 7.5-3Z\"/><circle cx=\"12\" cy=\"12\" r=\"2\"/>"
        )),
        "icons/toml.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2z\"/><path d=\"M8 5h8v8H8z\"/>"
        )),
        "icons/markdown.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M4 2L12 14L20 2H4zm0 10L12 22 20 10H4zm0-2L12 18 20 6H4zm0-2L12 14 20 2H4z\"/>"
        )),
        "icons/json.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M2 3h20a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z\"/><path d=\"M12 8l4 4 4-4\"/><path d=\"M12 16l4-4 4 4\"/>"
        )),
        "icons/lock.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M15 13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2m0 0h1a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-1\"/><path d=\"M11 7h2a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3h-2\"/>"
        )),
        "icons/git.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M3 7v6c0 3.308 2.692 6 6 6V19a3 3 0 0 0 6-6v-6c0-3.308-2.692 6-6-6S3 3.692 3 7z\"/><path d=\"M3 13h18v-6H3z\"/>"
        )),
        "icons/shell.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M4 14h2c1.105 0 2-.895 2-2s-.895-2-2-2H4c-1.105 0-2 .895-2 2s.895 2 2 2zM20 12h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2zM12 10h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2zM20 6h-2c-1.105 0-2 .895-2 2s.895-2-2-2z\"/>"
        )),
        "icons/ts_js.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M12 22c5.523 0 10-4.477 10-10S17.523 2 12 2 2 6.477 2 12s4.477 10 10 10z\"/><path d=\"M12 6l6 6M12 18l6-6\"/>"
        )),
        "icons/python.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M12 2c2.5 0 4.8 1 6.6 2.8s2.2 3 2.2 5.2-1 4.2-2.2 5.2-2.2 2.8-4.8 2.8-5.2-1-6.6-2.8-2.2-3-2.2-5.2 1-4.2 2.2-5.2 2.2-2.8 4.8-2.8Z\"/><ellipse cx=\"8\" cy=\"12\" rx=\"2\" ry=\"3\"/><ellipse cx=\"16\" cy=\"12\" rx=\"2\" ry=\"3\"/>"
        )),
        "icons/go.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M12 2c2.2 0 4.3 0.9 5.8 2.4s2.2 2.3 2.2 3.8-0.9 3.2-2.2 3.8-1.8 2.4-4.1 2.4-2.8-0.9-3.8-2.4-2.2-2.3-2.2-3.8 0.9-3.2 2.2-3.8 1.8-2.4 4.1-2.4Z\"/><path d=\"M9 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2ZM15 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2Z\"/>"
        )),
        "icons/html.svg" => Some(svg!(
            "0 0 24 24",
            "<polyline points=\"16 18 22 12 16 6\"/><polyline points=\"8 6 2 12 8 18\"/>"
        )),
        "icons/css.svg" => Some(svg!(
            "0 0 24 24",
            "<circle cx=\"12\" cy=\"8\" r=\"7\"/><circle cx=\"7\" cy=\"13\" r=\"3\"/><path d=\"M12 18a6 6 0 0 0 6-6\"/>"
        )),
        "icons/image.svg" => Some(svg!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><circle cx=\"8.5\" cy=\"8.5\" r=\"1.5\"/><path d=\"M21 15l-4.3-4.3\"/>"
        )),
        "icons/pdf.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z\"/><polyline points=\"14 2 14 8 20 8\"/><line x1=\"12\" y1=\"13\" x2=\"18\" y2=\"13\"/><line x1=\"12\" y1=\"17\" x2=\"18\" y2=\"17\"/><line x1=\"10\" y1=\"13\" x2=\"12\" y2=\"13\"/><line x1=\"14\" y1=\"17\" x2=\"16\" y2=\"17\"/>"
        )),
        "icons/c_cpp.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M2 12c0-2.8 1.1-5.5 3-7.5s2.8-1.5 3.8-1.5 2.8 0.5 3.8 1.5 1.5 2.2 1.5 3.5-0.5 2.8-1.5 3.8-2.2 1.5-3.5 1.5-2.8-1.1-3.8-3-1.1-2.8-3-3.8 0.5-3.8 1.5-3.8Z\"/><path d=\"M8 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2ZM16 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2Z\"/>"
        )),
        "icons/yaml.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M4 3h16v14H4z\"/><path d=\"M8 9l4 4 4-4\"/><path d=\"M8 13l4 4 4-4\"/>"
        )),
        "icons/license.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M12 22c5.523 0 10-4.477 10-10S17.523 2 12 2 2 6.477 2 12s4.477 10 10 10z\"/><path d=\"M12 8l4 4-4 4\"/>"
        )),
        "icons/file_default.svg" => Some(svg!(
            "0 0 24 24",
            "<path d=\"M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z\"/><polyline points=\"14 2 14 8 20 8\"/>"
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
