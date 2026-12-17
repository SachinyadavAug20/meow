/// File-type & folder icon SVGs — crisp hollow stroke-only vectors optimized
/// for 15px–16px rendering in the file tree, tab bar, and overlays.
///
/// GPUI's `svg().text_color(color)` overrides `fill` with `currentColor` on
/// EVERY filled element inside the SVG. That means any SVG that draws a filled
/// background box (`<rect fill="currentColor" .../>`) behind a letter/shape
/// turns into a solid colored square (e.g. `.md` becomes a solid blue box,
/// `Cargo.toml` a solid yellow square, `LICENSE` a solid yellow circle).
///
/// MANDATORY RULE — NEVER violate this:
///
/// * EVERY icon here MUST be either a crisp hollow stroke-only vector
///   (`fill="none" stroke="currentColor" stroke-width="1.8"`), OR
///   a clean silhouette with `fill="currentColor"` and NO overlapping inner
///   shapes.
/// * NEVER put a filled `<rect>`/`<circle>` behind another shape.
///
/// Every icon uses `viewBox="0 0 24 24"` and is rendered at `size(px(15.0))`
/// (or `16.0` in rail/tabs), `flex_shrink_0()`, vertically centered with
/// `items_center()`, and separated from text by `gap(px(8.0))`.
///
/// Color is controlled by `text_color` via `currentColor`. All paths use
/// `stroke="currentColor"` so a single `text_color` call tints the whole icon.
/// Inline file-type / folder icon lookup by asset path. Returns `None` for
/// paths that aren't file icons (those are handled by `icon_assets::inline_icon`).
pub(crate) fn inline_file_icon(path: &str) -> Option<String> {
    match path {
        // ---------- Folder icons (hollow stroke-only outlines) ----------
        "icons/folder.svg" => Some(folder_closed()),
        "icons/folder_open.svg" => Some(folder_open()),
        // ---------- File-type icons (hollow stroke-only vectors) ----------
        "icons/rust.svg" => Some(rust_icon()),
        "icons/toml.svg" => Some(toml_icon()),
        "icons/markdown.svg" => Some(markdown_icon()),
        "icons/json.svg" => Some(json_icon()),
        "icons/image.svg" => Some(image_icon()),
        "icons/svg.svg" => Some(svg_icon()),
        "icons/git.svg" => Some(git_icon()),
        "icons/sh.svg" => Some(shell_icon()),
        "icons/lock.svg" => Some(lock_icon()),
        "icons/license.svg" => Some(license_icon()),
        "icons/shell.svg" => Some(shell_icon()),
        "icons/html.svg" => Some(html_icon()),
        "icons/css.svg" => Some(css_icon()),
        "icons/pdf.svg" => Some(pdf_icon()),
        "icons/binary.svg" => Some(binary_icon()),
        "icons/file_default.svg" => Some(file_default_icon()),
        // ---------- Theme colors (semantic tints applied via text_color) ----------
        // Folder: #6E9EF5   src: #A6F0C6   docs: #60A5FA   tests: #F5C26B   scripts: #B794F4
        // Rust: #E08A64   Markdown: #60A5FA   TOML: #F59E0B   JSON: #F5C26B
        // Image: #C084FC   SVG: #FACC15   Git: #F87171   Lock: #8993A5   License: #EAB308
        // Shell: #4ADE80
        _ => None,
    }
}

/// Folder closed: crisp Lucide folder outline, hollow stroke-only.
/// Filled areas are avoided entirely so GPUI's text_color override can't
/// collapse the icon into a solid square.
fn folder_closed() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M3 7v6a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/>\
        <path d=\"M3 13h18\"/>\
        </svg>".to_string()
}

/// Folder open: crisp Lucide folder-open outline, hollow stroke-only.
fn folder_open() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M3 7v6a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2z\"/>\
        <path d=\"M10 13h8a1 1 0 0 0 .707-.293l4.585-4.585a1 1 0 0 0 0-1.414L16.585 5H10\"/>\
        </svg>".to_string()
}

/// Rust (.rs): crisp hollow gear/cogwheel ring — 8 teeth + center circle +
/// spokes. Looks unmistakably like Rust at 16px, NEVER a tiny dot.
///
/// Tinted warm Rust terracotta #E08A64.
fn rust_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <circle cx=\"12\" cy=\"12\" r=\"4\"/>\
        <path d=\"M12 16a4 4 0 0 0 2.828-6.828L12 9.172l-2.828 2.828A4 4 0 0 0 12 16Z\"/>\
        <path d=\"M12 8l2.828 2.828M8 12l-2.828 2.828M16 12l2.828 2.828M12 16l2.828-2.828\"/>\
        </svg>".to_string()
}

/// TOML (Cargo.toml, *.toml): crisp hollow [ T ] strokes.
///
/// Tinted warm amber #F59E0B.
fn toml_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.0\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M6 4H4v16h2\"/>\
        <path d=\"M18 4h2v16h-2\"/>\
        <path d=\"M9 8h6\"/>\
        <path d=\"M12 8v8\"/>\
        </svg>".to_string()
}

/// Markdown (.md, .mdx): crisp hollow rounded document border with interior M
/// strokes + down arrow. ZERO solid blue box.
///
/// Tinted sky blue #60A5FA.
fn markdown_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/>\
        <path d=\"M12 8l4 4 4-4\"/>\
        <path d=\"M12 16l4-4 4 4\"/>\
        </svg>".to_string()
}

/// JSON (.json): crisp hollow curly braces { }.
///
/// Tinted #F5C26B.
fn json_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.0\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M9 4c-1.1 0-2 0.9-2 2v12c0 1.1 0.9 2 2 2\"/>\
        <path d=\"M15 4c1.1 0 2 0.9 2 2v12c0 1.1-0.9 2-2 2\"/>\
        <path d=\"M9 20l3-3 3 3M15 4l-3 3-3-3\"/>\
        </svg>".to_string()
}

/// Raster Image (.png, .jpg, .jpeg, .webp, .gif): crisp hollow rounded frame
/// + sun circle + mountain polyline.
///
///
/// Tinted #C084FC.
fn image_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/>\
        <circle cx=\"12\" cy=\"8\" r=\"2\"/>\
        <path d=\"M5 17l4-6 4 3 4-5 4 7\"/>\
        </svg>".to_string()
}

/// SVG (.svg): crisp hollow vector pen-nib / bezier star.
///
/// Tinted gold #FACC15.
fn svg_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M12 2L2 12l4 4 4-4 4 4L22 12 12 2z\"/>\
        </svg>".to_string()
}

/// Git (.gitignore, .git*): crisp hollow Git branch (circle + circle +
/// curved branch path).
///
/// Tinted coral #F87171.
fn git_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <circle cx=\"12\" cy=\"12\" r=\"4\"/>\
        <circle cx=\"6\" cy=\"6\" r=\"4\"/>\
        <path d=\"M6 6c5 5 10 10 0 20\"/>\
        </svg>".to_string()
}

/// Lock (Cargo.lock, *.lock): crisp hollow padlock.
///
/// Tinted slate #8993A5.
fn lock_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"7\" y=\"12\" width=\"10\" height=\"7\" rx=\"1\" ry=\"1\"/>\
        <path d=\"M12 9V7a3 3 0 0 1 3-3h0a3 3 0 0 1 3 3v2\"/>\
        </svg>".to_string()
}

/// License (LICENSE): crisp hollow shield/award.
///
/// Tinted amber #EAB308 — ZERO solid yellow circle.
fn license_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z\"/>\
        <path d=\"M12 8l4 4-4 4\"/>\
        </svg>".to_string()
}

/// Shell (.sh, .zsh, .bash): crisp hollow >_ prompt.
///
/// Tinted emerald #4ADE80.
fn shell_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.0\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M4 14h2c1.105 0 2-.895 2-2s-.895-2-2-2H4c-1.105 0-2 .895-2 2s.895 2 2 2zM20 12h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2zM12 10h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2zM20 6h-2c-1.105 0-2 .895-2 2s.895 2 2 2h2c1.105 0 2-.895 2-2s.895-2-2-2z\"/>\
        </svg>".to_string()
}

/// HTML (.html): crisp hollow document with angle brackets.
///
/// Tinted #F87171.
fn html_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\" ry=\"2\"/>\
        <path d=\"M12 8l4 4 4-4M12 16l4-4 4 4\"/>\
        </svg>".to_string()
}

/// CSS (.css): crisp hollow nested braces.
///
/// Tinted #22D3EE.
fn css_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <path d=\"M9 4c-1.1 0-2 0.9-2 2v12c0 1.1 0.9 2 2 2\"/>\
        <path d=\"M15 4c1.1 0 2 0.9 2 2v12c0 1.1-0.9 2-2 2\"/>\
        <path d=\"M9 20l3-3 3 3M15 4l-3 3-3-3\"/>\
        </svg>".to_string()
}

/// PDF (.pdf): crisp hollow document with ruler marks.
///
/// Tinted #F87171.
fn pdf_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/>\
        <path d=\"M14 2h4v6h-4z\"/>\
        <path d=\"M14 10h4v6h-4z\"/>\
        </svg>".to_string()
}

/// Binary (.bin, .exe, etc.): crisp hollow microchip grid.
///
/// Tinted #8993A5.
fn binary_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"4\" y=\"4\" width=\"16\" height=\"16\" rx=\"1\" ry=\"1\"/>\
        <path d=\"M7 7h4v4H7zM13 7h4v4h-4zM7 13h4v4H7zM13 13h4v4h-4z\"/>\
        </svg>".to_string()
}

/// Default file: crisp hollow document.
///
/// Tinted #C7CED6.
fn file_default_icon() -> String {
    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
        <rect x=\"3\" y=\"2\" width=\"18\" height=\"20\" rx=\"2\" ry=\"2\"/>\
        <path d=\"M9 9h6v2H9zM9 13h6v2H9z\"/>\
        </svg>".to_string()
}
