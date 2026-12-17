use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, div, px};
use image::ImageReader;
use std::path::Path;

/// Checkerboard tile size (px) used to render transparency grids.
pub(crate) const CHECKER_TILE: f32 = 20.0;
/// Checkerboard dark tile color (`#0F1117`).
pub(crate) const CHECKER_DARK: u32 = 0x0F1117;
/// Checkerboard light tile color (`#F4F6F9`).
pub(crate) const CHECKER_LIGHT: u32 = 0xF4F6F9;

/// Render a checkerboard transparency grid that fills `view_w × view_h`, so
/// transparent SVG/PNG areas clearly show their alpha. Dark = `#0F1117`,
/// Light = `#F4F6F9`.
pub(crate) fn render_checkerboard(view_w: f32, view_h: f32) -> Div {
    let cols = (view_w / CHECKER_TILE).ceil().max(1.0) as usize;
    let rows = (view_h / CHECKER_TILE).ceil().max(1.0) as usize;
    let mut el = div().w(px(view_w)).h(px(view_h)).flex().flex_wrap();
    for r in 0..rows {
        for c in 0..cols {
            let light = (r + c) % 2 == 0;
            el = el.child(
                div()
                    .w(px(CHECKER_TILE))
                    .h(px(CHECKER_TILE))
                    .bg(Background::from(gpui::rgb(if light {
                        CHECKER_LIGHT
                    } else {
                        CHECKER_DARK
                    }))),
            );
        }
    }
    el
}

use crate::{theme::Theme, view::EditorView};

/// A small clickable icon button used in the preview toolbar.
pub(crate) fn icon_button<F>(
    _view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    label: &str,
    on_click: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .w(px(22.0))
        .h(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(gpui::px(4.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child(label.clone())
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    btn.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    btn
}

/// A pill-shaped toggle button used in the preview toolbar.
pub(crate) fn pill_button<F>(
    _view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    label: &str,
    _active: bool,
    on_click: F,
) -> Div
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .px(px(8.0))
        .py(px(5.0))
        .rounded(gpui::px(6.0))
        .text_xs()
        .cursor_pointer()
        .child(label.clone())
        .text_color(gpui::rgb(theme.fg_secondary))
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    btn.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this, cx);
            cx.stop_propagation();
            cx.notify();
        }));
    btn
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

/// Natural (intrinsic) dimensions of an image file in pixels.
///
/// Raster images (PNG/JPEG/WebP/GIF/etc.) are decoded from the file header
/// only — no full decode. SVGs are measured via `usvg` (the intrinsic
/// `viewBox`/`width`/`height`) without rasterizing.
pub(crate) fn natural_dimensions(path: &Path) -> Option<(f32, f32)> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if ext.eq_ignore_ascii_case("svg") {
        let data = std::fs::read(path).ok()?;
        let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).ok()?;
        let size = tree.size();
        let (w, h) = (size.width() as f32, size.height() as f32);
        if w > 0.0 && h > 0.0 {
            return Some((w, h));
        }
        None
    } else {
        ImageReader::open(path)
            .ok()?
            .into_dimensions()
            .ok()
            .map(|(w, h)| (w as f32, h as f32))
    }
}
