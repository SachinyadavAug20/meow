/// File-type & folder icon SVGs — rich, recognizable, filled-duotone glyphs
/// optimized for 15px–16px rendering in the file tree, tab bar, and overlays.
///
/// Every icon uses `viewBox="0 0 24 24"` and is rendered at `size(px(15.0))`
/// (or `16.0` in rail/tabs), `flex_shrink_0()`, vertically centered with
/// `items_center()`, and separated from text by `gap(px(8.0))`.
///
/// Color is controlled by `text_color` via `currentColor`. Filled shapes use
/// `fill="currentColor"`; hairline accents use `stroke="currentColor"`.
/// Duotone folder icons combine a soft fill (`fill-opacity="0.22"`) with a
/// crisp `stroke-width="1.6"` outline.
/// Build a color-tintable filled SVG string at runtime (`fill="currentColor"`).
macro_rules! svg_fill {
    ($viewbox:expr, $paths:expr) => {{
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"{}\" fill=\"currentColor\">{}</svg>",
            $viewbox, $paths
        )
    }};
}

/// Inline file-type / folder icon lookup by asset path. Returns `None` for
/// paths that aren't file icons (those are handled by `icon_assets::inline_icon`).
pub(crate) fn inline_file_icon(path: &str) -> Option<String> {
    match path {
        // ---------- Folder icons (duotone filled silhouettes) ----------
        "icons/folder.svg" => Some(folder_closed()),
        "icons/folder_open.svg" => Some(folder_open()),
        // ---------- File-type icons (filled semantic glyphs) ----------
        "icons/rust.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M12 2c2.8 0 5.5 1.1 7.5 3s1.5 3 1.5 5-0.5 3.8-1.5 5-2.2 3-3.5 3-2.8-1.1-3.5-3-1-2.4-1-3.8 0.5-2.8 1.5-3.8c2-1.9 4.7-3 7.5-3Z\"/><circle cx=\"12\" cy=\"12\" r=\"2\"/>"
        )),
        "icons/toml.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2z\"/><path d=\"M8 5h8v8H8z\"/>"
        )),
        "icons/markdown.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><path d=\"M12 8l4 4 4-4\"/><path d=\"M12 16l4-4 4 4\"/><path d=\"M8 13h8v1H8z\"/>"
        )),
        "icons/json.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><path d=\"M12 8l4 4 4-4\"/><path d=\"M12 16l4-4 4 4\"/>"
        )),
        "icons/yaml.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/><path d=\"M8 9l4 4 4-4\"/><path d=\"M8 13l4 4 4-4\"/>"
        )),
        "icons/svg.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M12 2L2 12l4 4 4-4 4 4L22 12 12 2z\"/><circle cx=\"12\" cy=\"12\" r=\"1.5\"/>"
        )),
        "icons/binary.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"4\" y=\"4\" width=\"16\" height=\"16\" rx=\"1\" ry=\"1\"/><rect x=\"7\" y=\"7\" width=\"4\" height=\"4\"/><rect x=\"13\" y=\"7\" width=\"4\" height=\"4\"/><rect x=\"7\" y=\"13\" width=\"4\" height=\"4\"/><rect x=\"13\" y=\"13\" width=\"4\" height=\"4\"/>"
        )),
        "icons/image.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\"/><circle cx=\"12\" cy=\"8\" r=\"2\"/><path d=\"M5 17l4-6 4 3 4-5 4 7\"/>"
        )),
        "icons/ts_js.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M12 2c5.523 0 10 4.477 10 10s-4.477 10-10 10S2 17.523 2 12 6.477 2 12 2z\"/><path d=\"M12 6l6 6M12 18l6-6\"/>"
        )),
        "icons/python.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M12 2c2.5 0 4.8 1 6.6 2.8s2.2 3 2.2 5.2-1 4.2-2.2 5.2-2.2 2.8-4.8 2.8-5.2-1-6.6-2.8-2.2-3-2.2-5.2 1-4.2 2.2-5.2 2.2-2.8 4.8-2.8Z\"/><ellipse cx=\"8\" cy=\"12\" rx=\"2\" ry=\"3\"/><ellipse cx=\"16\" cy=\"12\" rx=\"2\" ry=\"3\"/>"
        )),
        "icons/go.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M12 2c2.2 0 4.3 0.9 5.8 2.4s2.2 2.3 2.2 3.8-0.9 3.2-2.2 3.8-1.8 2.4-4.1 2.4-2.8-0.9-3.8-2.4-2.2-2.3-2.2-3.8 0.9-3.2 2.2-3.8 1.8-2.4 4.1-2.4Z\"/><path d=\"M9 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2ZM15 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2Z\"/>"
        )),
        "icons/sh.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M4 14h2c1.105 0 2-.895 2-2s-.895-2-2-2H4c-1.105 0-2 .895-2 2s.895 2 2 2zM20 12h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2zM12 10h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2zM20 6h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2z\"/>"
        )),
        "icons/c_cpp.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M2 12c0-2.8 1.1-5.5 3-7.5s2.8-1.5 3.8-1.5 2.8 0.5 3.8 1.5 1.5 2.2 1.5 3.5-0.5 2.8-1.5 3.8-2.2 1.5-3.5 1.5-2.8-1.1-3.8-3-1.1-2.8-3-3.8 0.5-3.8 1.5-3.8Z\"/><path d=\"M8 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2ZM16 12c0-1.1 0.9-2 2-2s2 0.9 2 2-0.9 2-2 2-2-0.9-2-2Z\"/>"
        )),
        "icons/git.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M3 7v6c0 3.308 2.692 6 6 6V19a3 3 0 0 0 6-6v-6c0-3.308-2.692 6-6-6S3 3.692 3 7z\"/><path d=\"M3 13h18v-6H3z\"/>"
        )),
        "icons/lock.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M15 13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2m0 0h1a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2h-1\"/><path d=\"M11 7h2a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3h-2\"/>"
        )),
        "icons/license.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<path d=\"M12 2c5.523 0 10 4.477 10 10S17.523 22 12 22 2 17.523 2 12s4.477-10 10-10z\"/><path d=\"M12 8l4 4-4 4\"/><path d=\"M9 14l3 3 3-3\"/>"
        )),
        "icons/html.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<polyline points=\"16 18 22 12 16 6\"/><polyline points=\"8 6 2 12 8 18\"/>"
        )),
        "icons/css.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<circle cx=\"12\" cy=\"8\" r=\"7\"/><circle cx=\"7\" cy=\"13\" r=\"3\"/><path d=\"M12 18a6 6 0 0 0 6-6\"/>"
        )),
        "icons/pdf.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/><path d=\"M14 2h4v6h-4z\"/><path d=\"M14 10h4v6h-4z\"/><path d=\"M10 14h4v2h-4z\"/>"
        )),
        "icons/file_default.svg" => Some(svg_fill!(
            "0 0 24 24",
            "<rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/><path d=\"M9 9h6v2H9z\"/><path d=\"M9 13h6v2H9z\"/>"
        )),
        // ---------- Special folder tints handled by color in icons.rs ----------
        _ => None,
    }
}

/// Folder closed: solid rounded folder silhouette.
/// `fill="currentColor" fill-opacity="0.88"` for high-legibility at 16px.
fn folder_closed() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"currentColor\" fill-opacity=\"0.88\">\
    <path d=\"M3 7v6a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/>\
    <path d=\"M3 13h18\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" fill=\"none\"/>\
    <path d=\"M3 5h9\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" fill=\"none\"/>\
    </svg>"
        .to_string()
}

/// Folder open: distinct open-flap silhouette with offset upper flap.
fn folder_open() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"currentColor\" fill-opacity=\"0.88\">\
    <path d=\"M3 7v6a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/>\
    <path d=\"M10 13h8a1 1 0 0 0 .707-.293l4.585-4.585a1 1 0 0 0 0-1.414L16.585 5H10\"/>\
    <path d=\"M3 5h9\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" fill=\"none\"/>\
    </svg>"
        .to_string()
}
