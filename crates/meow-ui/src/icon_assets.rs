/// Inline color-tintable SVG icons for the Explorer, Tab Bar, Breadcrumb, and
/// overlays.
///
/// Every icon uses `viewBox="0 0 16 16"` with a crisp `1.4px` stroke weight,
/// rounded caps/joins, and `stroke="currentColor"` so `text_color` tints them
/// to match the active theme. Pixel-snapped at 15px–16px they stay sharp and
/// Lucide/Zed-style clean — never garish, never generic clip-art.
macro_rules! svg {
    ($paths:expr) => {{
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
            $paths
        )
    }};
}

/// Macro for explicitly filled (solid geometric) icons.
macro_rules! svg_fill {
    ($paths:expr) => {{
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\" viewBox=\"0 0 16 16\" fill=\"currentColor\">{}</svg>",
            $paths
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

/// Inline SVG icon lookup by asset path. Asset paths must exactly match the
/// `IconKind` mappings in [`crate::icons`].
fn inline_icon(path: &str) -> Option<String> {
    match path {
        // ---------- Folders ----------
        "icons/folder.svg" => Some(svg!(
            "<path d=\"M3 7v6a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/><path d=\"M3 13h10\"/><path d=\"M3 5h6\"/>"
        )),
        "icons/folder_open.svg" => Some(svg!(
            "<path d=\"M3 7v6a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/><path d=\"M7 13h6l-3 3\"/>"
        )),

        // ---------- Languages / file types ----------
        "icons/rust.svg" => Some(svg!(
            "<path d=\"M8 2l2.5 5 2.5-5z\"/><path d=\"M8 8l4 4-4 2-4-4z\"/><circle cx=\"8\" cy=\"7\" r=\"1\"/>"
        )),
        "icons/markdown.svg" => Some(svg!(
            "<path d=\"M4 2L8 8L12 2H4z\"/><path d=\"M4 6L8 12L12 6H4z\"/><path d=\"M4 10L8 16L12 10H4z\"/>"
        )),
        "icons/json.svg" => Some(svg!(
            "<path d=\"M2 3h12a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z\"/><path d=\"M8 6l2 2 2-2\"/><path d=\"M8 10l2-2 2 2\"/>"
        )),
        "icons/toml.svg" => Some(svg!(
            "<path d=\"M3 3h10a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z\"/><path d=\"M6 6h4v4H6z\"/>"
        )),
        "icons/yaml.svg" => Some(svg!(
            "<path d=\"M3 3h10v10H3z\"/><path d=\"M6 6l4 4 4-4\"/><path d=\"M6 10l4 4 4-4\"/>"
        )),
        "icons/python.svg" => Some(svg!(
            "<path d=\"M6 2c1 0 2 0.4 2.8 1.2s1.4 1.4 1.4 2.2-0.4 1.8-1.4 2.2-1.2 1.2-2.2 1.2S3.4 7.4 2.6 6.4s0.6-1.4 0.6-2.2c0-0.8 0.4-1.2 0.6-1.4 0.2-0.2 0.6-0.4 0.6-0.4z\"/><circle cx=\"4\" cy=\"6\" r=\"1\"/><circle cx=\"8\" cy=\"6\" r=\"1\"/>"
        )),
        "icons/go.svg" => Some(svg!(
            "<path d=\"M6 2c1 0 2 0.4 2.8 1.2s1.4 1.4 1.4 2.2-0.4 1.8-1.4 2.2-1.2 1.2-2.2 1.2S3.4 7.4 2.6 6.4s0.6-1.4 0.6-2.2c0-0.8 0.4-1.2 0.6-1.4 0.2-0.2 0.6-0.4 0.6-0.4z\"/><circle cx=\"4\" cy=\"6\" r=\"1\"/><circle cx=\"8\" cy=\"6\" r=\"1\"/>"
        )),
        "icons/ts_js.svg" => Some(svg!(
            "<circle cx=\"8\" cy=\"8\" r=\"6\"/><path d=\"M8 4l3 3M8 12l3-3\"/>"
        )),
        "icons/c_cpp.svg" => Some(svg!(
            "<path d=\"M3 8c0-1 0.4-2 1.2-2.8s1.6-0.8 2.4-0.8c0.8 0 1.6 0.4 2.2 1.2s0.8 1.6 0.8 2.4-0.4 1.6-1.2 2.2-1.2 0.8-2 0.8S4 12 3.2 11.2s-0.8 1.2-0.8 2c0 1 0.4 2 1.2 2.8 0.8 0.8 1.6 1.2 2 1.2s2-0.4 2.8-1.2 1.2-1.6 1.2-2.4c0-1-0.4-2-1.2-2.8-0.8-0.8-1.6-1.2-2-1.2S4 5.4 3.2 6.2z\"/><circle cx=\"5\" cy=\"8\" r=\"1\"/><circle cx=\"11\" cy=\"8\" r=\"1\"/>"
        )),
        "icons/shell.svg" => Some(svg!(
            "<path d=\"M3 9h2c0.6 0 1-0.4 1-1s-0.4-1-1-1H3c-0.6 0-1 0.4-1 1s0.4 1 1 1z\"/><path d=\"M13 8h-2c-0.6 0-1 0.4-1 1s0.4 1 1 1h2c0.6 0 1-0.4 1-1s-0.4-1-1-1z\"/><path d=\"M8 6h2c0.6 0 1-0.4 1-1s-0.4-1-1-1H8c-0.6 0-1 0.4-1 1s0.4 1 1 1z\"/><path d=\"M13 4h-2c-0.6 0-1 0.4-1 1s0.4 1 1 1h2c0.6 0 1-0.4 1-1s-0.4-1-1-1z\"/>"
        )),
        "icons/html.svg" => Some(svg!(
            "<path d=\"M8 2l4 6-4 2-4-2z\"/><path d=\"M8 8l4 4-4 2-4-4z\"/><circle cx=\"8\" cy=\"8\" r=\"1\"/>"
        )),
        "icons/css.svg" => Some(svg!(
            "<path d=\"M3 4h10a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z\"/><path d=\"M6 6h4v4H6z\"/>"
        )),
        "icons/pdf.svg" => Some(svg!(
            "<path d=\"M8 2h5v12H8z\"/><path d=\"M8 6h4\"/><path d=\"M8 9h4\"/><path d=\"M8 12h4\"/>"
        )),
        "icons/image.svg" => Some(svg!(
            "<path d=\"M5 3h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z\"/><path d=\"M8 8l2 2 4-4\"/><circle cx=\"7\" cy=\"7\" r=\"1\"/>"
        )),
        "icons/lock.svg" => Some(svg!(
            "<path d=\"M10 7h2a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h2\"/><path d=\"M8 9h2\"/><circle cx=\"8\" cy=\"7\" r=\"1\"/>"
        )),
        "icons/git.svg" => Some(svg!(
            "<path d=\"M3 8v4c0 2 1.6 3.6 3.6 4V13a2 2 0 0 0 4-4V8c0-2-1.6-3.6-3.6-4S3 6 3 8z\"/><path d=\"M3 11h8\"/><circle cx=\"7\" cy=\"8\" r=\"1\"/>"
        )),
        "icons/license.svg" => Some(svg!(
            "<path d=\"M3 3h10a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z\"/><path d=\"M6 6l2 2-2 2\"/>"
        )),

        // ---------- Generic file / UI ----------
        "icons/file_default.svg" => Some(svg!(
            "<path d=\"M8 2h5v10H8z\"/><polyline points=\"8 2 8 8 12 8\"/>"
        )),
        "icons/chevron_right.svg" => Some(svg!("<path d=\"M6 4l4 4-4 4\"/>")),
        "icons/chevron_down.svg" => Some(svg!("<path d=\"M10 12l-4-4-4 4\"/>")),
        "icons/search.svg" => Some(svg!(
            "<circle cx=\"7\" cy=\"7\" r=\"5\"/><path d=\"m11 11-2-2\"/>"
        )),
        "icons/file_search.svg" => Some(svg!(
            "<rect x=\"2\" y=\"2\" width=\"12\" height=\"12\" rx=\"1\" ry=\"1\"/><circle cx=\"7\" cy=\"7\" r=\"3\"/><path d=\"m10 10-2-2\"/>"
        )),
        "icons/close.svg" => Some(svg!("<path d=\"M4 4l8 8\"/><path d=\"M12 4l-8 8\"/>")),
        "icons/plus.svg" => Some(svg!("<path d=\"M8 3v6M3 8h6\"/>")),
        "icons/power.svg" => Some(svg!(
            "<circle cx=\"8\" cy=\"8\" r=\"5\"/><path d=\"M8 3v4\"/><path d=\"M8 13h0.1\"/>"
        )),
        "icons/book_open.svg" => Some(svg!(
            "<path d=\"M2 3h4a3 3 0 0 1 3 3v6a2 2 0 0 0-2-2H2z\"/><path d=\"M14 3h-4a3 3 0 0 0-3 3v6a2 2 0 0 1 2-2h5z\"/>"
        )),
        "icons/code.svg" => Some(svg!(
            "<path d=\"M14 6l-4 4-4-4\"/><polyline points=\"4 8 14 8\"/><path d=\"M4 10l4 4 4-4\"/>"
        )),
        "icons/gear.svg" => Some(svg!(
            "<circle cx=\"8\" cy=\"8\" r=\"2\"/><path d=\"M10.4 10.2a0.6 0.6 0 0 1 0 0.8l-0.4 0.4a0.6 0.6 0 0 1-0.8 0l-0.4-0.4a0.6 0.6 0 0 0-0.8 0l-0.4 0.4a0.6 0.6 0 0 0 0 0.8l0.4 0.4a0.6 0.6 0 0 0 0.8 0l0.4-0.4a0.6 0.6 0 0 1 0.8 0l0.4 0.4a0.6 0.6 0 0 1 0 0.8L8 11.2a0.6 0.6 0 0 1-0.8 0l-0.4-0.4a0.6 0.6 0 0 1 0-0.8l0.4-0.4a0.6 0.6 0 0 0 0-0.8l-0.4-0.4a0.6 0.6 0 0 0-0.8 0l-0.4 0.4a0.6 0.6 0 0 0 0-0.8l0.4-0.4a0.6 0.6 0 0 1 0-0.8L7.2 8a0.6 0.6 0 0 1 0.8 0l0.4 0.4a0.6 0.6 0 0 1 0 0.8z\"/>"
        )),

        // ---------- Home / rail / overlays ----------
        "icons/cat_paw.svg" => Some(svg_fill!(
            "<circle cx=\"8\" cy=\"8\" r=\"5\"/><circle cx=\"4.5\" cy=\"4\" r=\"1\"/><circle cx=\"11.5\" cy=\"4\" r=\"1\"/><circle cx=\"8\" cy=\"12\" r=\"1\"/>"
        )),
        "icons/cat_logo.svg" => Some(svg!(
            "<path d=\"M13 3 Q19 2 27 13 Q19 24 13 27 Q7 24 13 13\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linejoin=\"round\" fill=\"none\"/><path d=\"M19 20 Q25 15 19 10\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\"/>"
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
