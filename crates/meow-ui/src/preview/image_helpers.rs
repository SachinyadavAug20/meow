use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px,
};
use image::ImageReader;
use std::path::Path;

/// Checkerboard tile size (px) used to render transparency grids.
pub(crate) const CHECKER_TILE: f32 = 16.0;
/// Checkerboard dark tile color (`#1A1E28`) — subtle, VS Code/Figma dark-mode
/// style. Never the harsh `#0F1117`/`#F4F6F9` that blinded previews.
pub(crate) const CHECKER_DARK: u32 = 0x1A1E28;
/// Checkerboard light tile color (`#202532`).
pub(crate) const CHECKER_LIGHT: u32 = 0x202532;
/// Solid light background for the `Light` inspect mode (`#F1F5F9`).
pub(crate) const CHECKER_LIGHT_MODE: u32 = 0xF1F5F9;

use crate::{preview::BgMode, preview::PreviewState, theme::Theme, view::EditorView};

/// A small clickable icon button used in the preview toolbar.
///
/// Rendered as a crisp 24×24 hoverable pill so the zoom "-" / "+" targets are
/// easy to hit and read as a single control family with the fit/bg pills.
pub(crate) fn icon_button<F>(
    _view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    id: &'static str,
    label: &str,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .id(id)
        .h(px(22.0))
        .min_w(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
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
    id: &'static str,
    label: &str,
    _active: bool,
    on_click: F,
) -> Stateful<Div>
where
    F: Fn(&mut EditorView, &mut Context<EditorView>) + 'static,
{
    let label = label.to_string();
    let mut btn = div()
        .id(id)
        .h(px(22.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_secondary))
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

/// Cached file size + natural image dimensions so `render()` and
/// `status_bar_metadata()` never re-open images or re-parse SVGs at 120 FPS.
pub(crate) fn cached_file_size(path: &Path) -> Option<u64> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;
    thread_local! {
        static SIZE_CACHE: RefCell<HashMap<PathBuf, Option<u64>>> = RefCell::new(HashMap::new());
    }
    SIZE_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(&hit) = cache.get(path) {
            return hit;
        }
        let sz = std::fs::metadata(path).ok().map(|m| m.len());
        if cache.len() >= 32 {
            cache.clear();
        }
        cache.insert(path.to_path_buf(), sz);
        sz
    })
}

/// Natural (intrinsic) dimensions of an image file in pixels (cached per path).
///
/// Raster images (PNG/JPEG/WebP/GIF/etc.) are decoded from the file header
/// only — no full decode. SVGs are measured via `usvg` without rasterizing.
pub(crate) fn natural_dimensions(path: &Path) -> Option<(f32, f32)> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;
    thread_local! {
        static DIMS_CACHE: RefCell<HashMap<PathBuf, Option<(f32, f32)>>> = RefCell::new(HashMap::new());
    }
    DIMS_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(&hit) = cache.get(path) {
            return hit;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let dims = if ext.eq_ignore_ascii_case("svg") {
            let data = std::fs::read(path).ok();
            let tree = data
                .as_deref()
                .and_then(|d| usvg::Tree::from_data(d, &usvg::Options::default()).ok());
            tree.and_then(|t| {
                let s = t.size();
                (s.width() > 0.0 && s.height() > 0.0).then_some((s.width(), s.height()))
            })
        } else {
            ImageReader::open(path)
                .ok()
                .and_then(|r| r.into_dimensions().ok())
                .map(|(w, h)| (w as f32, h as f32))
        };
        if cache.len() >= 32 {
            cache.clear();
        }
        cache.insert(path.to_path_buf(), dims);
        dims
    })
}

// -----------------------------------------------------------------------------
// Preview control groups (zoom %, fit toggle, background cycle)
// -----------------------------------------------------------------------------

/// Zoom control group: zoom-out button, zoom % pill, zoom-in button, fit
/// toggle pill. Highlighted when fit mode is active.
///
/// All targets are crisp 24×24 hoverable pills with 1px hairline dividers
/// between them, so the group reads as one cohesive control.
pub(crate) fn render_zoom_group(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    state: &PreviewState,
) -> Div {
    let mut group = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_secondary));

    group = group.child(icon_button(
        view,
        cx,
        theme,
        "img-zoom-out",
        "-",
        move |v, cx| {
            v.zoom_preview_out(cx);
        },
    ));
    group = group.child(divider(theme));
    group = group.child(
        div()
            .w(px(24.0))
            .h(px(24.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .rounded_none()
            .text_xs()
            .text_color(gpui::rgb(theme.fg_primary))
            .child(format!("{}%", state.zoom_percent())),
    );
    group = group.child(divider(theme));
    group = group.child(icon_button(
        view,
        cx,
        theme,
        "img-zoom-in",
        "+",
        move |v, cx| {
            v.zoom_preview_in(cx);
        },
    ));
    group = group.child(divider(theme));
    // Fit toggle: highlighted with accent_soft fill + accent border + accent
    // text when fit mode is on; otherwise a quiet hoverable pill.
    let fit_btn = pill_button(
        view,
        cx,
        theme,
        "img-fit-toggle",
        if state.fit { "Fit" } else { "1:1" },
        state.fit,
        move |v, cx| v.toggle_preview_fit(cx),
    );
    let fit_btn = if state.fit {
        fit_btn
            .bg(Background::from(theme.accent_soft()))
            .border_1()
            .border_color(gpui::rgb(theme.accent))
            .text_color(gpui::rgb(theme.accent))
    } else {
        fit_btn
    };
    group = group.child(fit_btn);
    group
}

/// 1px vertical hairline divider used between toolbar control groups.
fn divider(theme: &Theme) -> Div {
    div()
        .w(px(1.0))
        .h(px(14.0))
        .bg(Background::from(gpui::rgb(theme.border_subtle)))
}

/// Background toggle pill: cycles through Checker / Dark / Light inspect modes.
pub(crate) fn render_bg_toggle(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    state: &PreviewState,
) -> Stateful<Div> {
    let label = match state.bg {
        BgMode::Checker => "Checker",
        BgMode::Dark => "Dark",
        BgMode::Light => "Light",
    };
    pill_button(
        view,
        cx,
        theme,
        "img-bg-toggle",
        label,
        true,
        move |v, cx| v.cycle_preview_bg(cx),
    )
}
