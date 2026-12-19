use gpui::{Background, ParentElement, Styled, div, px};

use crate::theme::Theme;

/// Detect format from magic bytes / extension.
pub(crate) fn detect_format(path: &std::path::Path) -> String {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    match ext {
        "wasm" => return "WebAssembly".to_string(),
        "zip" => return "ZIP archive".to_string(),
        "so" | "dll" => return "Shared library".to_string(),
        "exe" | "bin" => return "Executable".to_string(),
        "o" | "obj" | "a" => return "Object file".to_string(),
        _ => {}
    }
    let Ok(bytes) = std::fs::read(path) else {
        return "Binary".to_string();
    };
    match &bytes[..4.min(bytes.len())] {
        b"\x7fELF" => "ELF binary".to_string(),
        b"PK\x03\x04" => "ZIP archive".to_string(),
        b"\x89PNG" => "PNG image".to_string(),
        b"%PDF" => "PDF document".to_string(),
        b"\xff\xd8\xff" => "JPEG image".to_string(),
        b"GIF8" => "GIF image".to_string(),
        b"BM" => "BMP image".to_string(),
        b"%!" => "PostScript".to_string(),
        _ if bytes
            .iter()
            .take(64)
            .all(|b| b.is_ascii() || *b == 0 || *b == b'\n' || *b == b'\r' || *b == b'\t') =>
        {
            "Text-like".to_string()
        }
        _ => "Binary".to_string(),
    }
}

/// Format a byte count into a human-readable size (e.g. `142 KB`).
pub(crate) fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < UNITS.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", size as u64, UNITS[idx])
    } else {
        format!("{:.1} {}", size, UNITS[idx])
    }
}

/// Muted column header row for the hex dump: OFFSET, two hex groups, ASCII.
/// Separated from the dump by a 1px hairline.
pub(crate) fn binary_header(theme: &Theme) -> gpui::Div {
    div()
        .h(px(28.0))
        .px(px(16.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .flex_row()
        .items_center()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child(div().w(px(84.0)).flex_shrink_0().child("OFFSET"))
        .child(
            div()
                .w(px(208.0))
                .flex_shrink_0()
                .child("00 01 02 03 04 05 06 07"),
        )
        .child(div().w(px(16.0)).flex_shrink_0())
        .child(
            div()
                .w(px(208.0))
                .flex_shrink_0()
                .child("08 09 0A 0B 0C 0D 0E 0F"),
        )
        .child(div().w(px(168.0)).flex_shrink_0().child("ASCII"))
}

/// Hex + ASCII dump of the first 512 bytes.
///
/// Each row: `00000000  XX XX XX XX XX XX XX XX  XX XX XX XX XX XX XX XX  ........`
/// Uses `whitespace_nowrap()` so rows never wrap mid-byte, with fixed-width
/// monospace columns and horizontal scroll for long files. Left-aligned
/// inside the centered reading column.
pub(crate) fn hex_dump(path: &std::path::Path, theme: &Theme) -> gpui::Div {
    let mut el = div().flex().flex_col().gap(px(1.0)).whitespace_nowrap();
    let Ok(bytes) = std::fs::read(path) else {
        return el.child("Unable to read file");
    };
    let limit = bytes.len().min(512);
    for (chunk_idx, chunk) in bytes[..limit].chunks(16).enumerate() {
        // Subtle zebra tint on alternating rows for effortless scanning.
        let row = hex_row(chunk, chunk_idx * 16, theme);
        if chunk_idx % 2 == 1 {
            el = el.child(
                div()
                    .bg(Background::from(gpui::Rgba {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 0.015,
                    }))
                    .child(row),
            );
        } else {
            el = el.child(row);
        }
    }
    el
}

fn hex_row(bytes: &[u8], offset: usize, theme: &Theme) -> gpui::Div {
    // Offset column: subtle theme.accent so it reads as a structural label,
    // not data, on both dark and light themes.
    let offset_color = theme.accent;

    let mut row = div()
        .flex()
        .flex_row()
        .items_start()
        .text_xs()
        .font_family("monospace".to_string())
        .whitespace_nowrap();

    row = row.child(
        div()
            .w(px(84.0))
            .flex_shrink_0()
            .text_color(gpui::rgb(offset_color))
            .child(format!("{offset:08X}")),
    );

    // Hex left group (bytes 0-7): tightly packed in a 208px column (8 × 26px).
    let mut left = div()
        .flex()
        .flex_row()
        .items_start()
        .w(px(208.0))
        .flex_shrink_0();
    for b in bytes.iter().take(8) {
        left = left.child(
            div()
                .w(px(26.0))
                .flex_shrink_0()
                .text_color(gpui::rgb(theme.fg_primary))
                .child(format!("{b:02X}")),
        );
    }
    row = row.child(left);

    // Mid separator gap between the two hex groups.
    row = row.child(div().w(px(16.0)).flex_shrink_0());

    // Hex right group (bytes 8-15): tightly packed in a 208px column.
    let mut right = div()
        .flex()
        .flex_row()
        .items_start()
        .w(px(208.0))
        .flex_shrink_0();
    let present = bytes.len().saturating_sub(8).min(8);
    for b in bytes.iter().skip(8).take(8) {
        right = right.child(
            div()
                .w(px(26.0))
                .flex_shrink_0()
                .text_color(gpui::rgb(theme.fg_primary))
                .child(format!("{b:02X}")),
        );
    }
    // Pad the partial right group so columns stay aligned.
    for _ in present..8 {
        right = right.child(div().w(px(26.0)).flex_shrink_0().child(""));
    }
    row = row.child(right);

    // ASCII column: theme.fg_secondary, fixed width so it never collapses.
    let ascii: String = bytes
        .iter()
        .map(|b| {
            if (32..=126).contains(b) {
                *b as char
            } else {
                '.'
            }
        })
        .collect();
    row = row.child(
        div()
            .w(px(168.0))
            .flex_shrink_0()
            .text_color(gpui::rgb(theme.fg_secondary))
            .child(ascii),
    );

    row
}
