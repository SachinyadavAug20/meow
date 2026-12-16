/// Binary / unknown non-text file inspector card.
///
/// Shows file size, detected format from magic bytes, and a hex + ASCII dump
/// of the first 512 bytes, plus an "Open as Text" button.
use std::path::Path;

use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, div, px};

use crate::{preview::PreviewState, theme::Theme, view::EditorView};

/// Render a binary inspector tab.
pub fn render_binary_view(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    path: &Path,
    _state: &PreviewState,
) -> Div {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let format = detect_format(path);

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(
            div()
                .h(px(36.0))
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .border_b_1()
                .border_color(gpui::rgb(theme.border_subtle))
                .flex()
                .items_center()
                .px(px(10.0))
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(gpui::rgb(theme.fg_primary))
                                .child(file_name),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(gpui::rgb(theme.fg_muted))
                                .child(format!("{format}  ·  {}", format_size(size))),
                        ),
                )
                .child(div().flex_1())
                .child(open_as_text_button(view, cx, theme, path)),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .bg(Background::from(gpui::rgb(0x0f0f0f)))
                .justify_center()
                .child(hex_dump(path)),
        )
}

fn open_as_text_button(
    _view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    path: &Path,
) -> Div {
    let path_buf = path.to_path_buf();
    let mut btn = div()
        .w(px(120.0))
        .h(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(gpui::px(4.0))
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .text_xs()
        .text_color(gpui::rgb(theme.accent))
        .cursor_pointer()
        .child("Open as Text")
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    btn.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_file(path_buf.clone(), cx);
            cx.stop_propagation();
            cx.notify();
        }));
    btn
}

/// Detect format from magic bytes / extension.
fn detect_format(path: &Path) -> String {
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

/// Hex + ASCII dump of the first 512 bytes.
///
/// Each row: `00000000  XX XX XX XX XX XX XX XX  XX XX XX XX XX XX XX XX  ........`
/// Uses `whitespace_nowrap()` so rows never wrap mid-byte, with fixed-width
/// monospace columns and horizontal scroll for long files.
fn hex_dump(path: &Path) -> Div {
    let mut el = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(1.0))
        .whitespace_nowrap();
    let Ok(bytes) = std::fs::read(path) else {
        return el.child("Unable to read file");
    };
    let limit = bytes.len().min(512);
    for (chunk_idx, chunk) in bytes[..limit].chunks(16).enumerate() {
        el = el.child(hex_row(chunk, chunk_idx * 16));
    }
    el
}

fn hex_row(bytes: &[u8], offset: usize) -> Div {
    // Offset column: 8 hex digits, fixed width.
    let _ = bytes[0]; // placeholder

    let mut row = div()
        .flex()
        .flex_row()
        .items_start()
        .gap(px(12.0))
        .text_xs()
        .font_family("monospace".to_string())
        .text_color(gpui::rgb(0x565f89))
        .whitespace_nowrap();

    // Offset: 8 hex digits, fixed width, no shrink.
    row = row.child(
        div()
            .w(px(92.0))
            .flex_shrink_0()
            .child(format!("{offset:08X}")),
    );

    // 16 hex bytes, split into two groups of 8 with a wider gap between.
    // Left group (bytes 0-7).
    row = row.child(div().w(px(210.0)).flex_shrink_0().flex().items_start());
    for (_, b) in bytes.iter().enumerate().take(8) {
        row = row.child(div().w(px(16.0)).flex_shrink_0().child(format!("{b:02X}")));
    }

    // Right group (bytes 8-15).
    row = row.child(div().w(px(210.0)).flex_shrink_0().flex().items_start());
    for (_, b) in bytes.iter().enumerate().skip(8).take(8) {
        row = row.child(div().w(px(16.0)).flex_shrink_0().child(format!("{b:02X}")));
    }
    // Pad partial right group to keep column alignment.
    for _ in (bytes.len().saturating_sub(8)).min(8)..8 {
        row = row.child(div().w(px(16.0)).flex_shrink_0().child(""));
    }

    // ASCII column: flexible, minimum width to prevent collapse.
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
            .flex_1()
            .min_w(px(140.0))
            .text_color(gpui::rgb(0xc0caf5))
            .child(ascii),
    );

    row
}

fn format_size(bytes: u64) -> String {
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
