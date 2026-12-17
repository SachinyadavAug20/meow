use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Bounds, Context, Div, FontWeight, ObjectFit, ParentElement, Pixels, Point, Size,
    Styled, StyledImage, Window, canvas, div, fill, px,
};

use crate::{
    icons::file_icon,
    preview::image_helpers::{
        CHECKER_DARK, CHECKER_LIGHT, CHECKER_LIGHT_MODE, CHECKER_TILE, format_size, icon_button,
        natural_dimensions, pill_button,
    },
    preview::{BgMode, PreviewState, preview_toolbar_height},
    theme::Theme,
    view::EditorView,
};

/// Render a raster/SVG image preview tab for an image or PDF buffer.
///
/// Layout: top toolbar (`h(px(36.0))`) + centered scrollable image viewport.
///
/// Images are **never cropped**: `ObjectFit::Contain` is used everywhere. In
/// `Fit` mode the image scales to fill the viewport; in manual zoom mode the
/// image is rendered at its natural size × zoom inside a scrollable viewport.
///
/// The transparency backdrop is painted by a `gpui::canvas` that is
/// `.absolute().inset_0()` — zero layout impact, so it never shifts or pushes
/// the actual `gpui::img` off screen. Tiles are low-contrast `16×16`
/// (`#1A1E28` / `#202532`, VS Code/Figma dark-mode style), never the harsh
/// `#0F1117`/`#F4F6F9`.
pub fn render_image_view(
    view: &mut EditorView,
    _window: &mut Window,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    path: &Path,
    state: &PreviewState,
) -> Div {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("image")
        .to_string();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_uppercase();
    let format_label = match ext.as_str() {
        "SVG" => "SVG",
        "WEBP" => "WEBP",
        _ => ext.as_str(),
    };
    let file_size = std::fs::metadata(path)
        .ok()
        .map(|m| format_size(m.len()))
        .unwrap_or_else(|| "--".to_string());
    let (nat_w, nat_h) = natural_dimensions(path).unwrap_or((320.0, 240.0));

    // Background surface depends on the chosen inspect mode. For `Checker` the
    // canvas paints the tile grid over this base color.
    let stage_bg = match state.bg {
        BgMode::Dark => gpui::rgb(0x12151C),
        BgMode::Light => gpui::rgb(CHECKER_LIGHT_MODE), // #F1F5F9
        BgMode::Checker => gpui::rgb(CHECKER_DARK),     // #1A1E28 base, tiled over
    };

    // The image element itself: never cropped, `ObjectFit::Contain` everywhere.
    let img = if state.fit {
        gpui::img(path.to_path_buf())
            .max_w_full()
            .max_h_full()
            .object_fit(ObjectFit::Contain)
    } else {
        let w = px(nat_w * state.zoom);
        let h = px(nat_h * state.zoom);
        gpui::img(path.to_path_buf())
            .w(w)
            .h(h)
            .object_fit(ObjectFit::Contain)
    };

    // Foreground image wrapper: centered image with breathing-room padding so
    // `Fit` mode never rams the image flush against the toolbar or status bar.
    // In manual zoom mode the image sits at natural size × zoom inside this
    // scrollable wrapper.
    let image_wrapper = div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(px(32.0))
        .overflow_hidden()
        .child(img);

    // Image stage: the viewport behind the image. A `gpui::canvas` painted
    // `.absolute().inset_0()` draws the checkerboard tiles with zero layout
    // impact (it never pushes or shifts the image).
    let viewport = div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .bg(Background::from(stage_bg))
        .when(state.bg == BgMode::Checker, |this| {
            this.child(
                canvas(
                    move |_bounds, _, _| {},
                    move |bounds, _, window, _cx| {
                        paint_checkerboard(window, bounds);
                    },
                )
                .absolute()
                .inset_0(),
            )
        })
        .child(image_wrapper);

    let toolbar = render_toolbar(
        view,
        cx,
        theme,
        state,
        &file_name,
        format_label,
        &file_size,
        path,
        nat_w,
        nat_h,
    );

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .h_full()
        .w_full()
        .child(toolbar)
        .child(viewport)
}

/// Paint the 16×16 transparency checkerboard tiles inside `bounds` using the
/// low-level `window.paint_quad` API. Zero flex layout impact.
fn paint_checkerboard(window: &mut Window, bounds: Bounds<Pixels>) {
    let tile = px(CHECKER_TILE);
    let width = bounds.size.width.to_f64() as f32;
    let height = bounds.size.height.to_f64() as f32;
    let cols = (width / CHECKER_TILE).ceil().max(1.0) as i32;
    let rows = (height / CHECKER_TILE).ceil().max(1.0) as i32;
    for r in 0..rows {
        for c in 0..cols {
            let light = (r + c) % 2 == 0;
            let color = if light { CHECKER_LIGHT } else { CHECKER_DARK };
            let x = c as f32 * CHECKER_TILE;
            let y = r as f32 * CHECKER_TILE;
            let tile_bounds = Bounds::new(Point::new(px(x), px(y)), Size::new(tile, tile));
            window.paint_quad(fill(tile_bounds, Background::from(gpui::rgb(color))));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_toolbar(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    state: &PreviewState,
    file_name: &str,
    format_label: &str,
    file_size: &str,
    path: &Path,
    nat_w: f32,
    nat_h: f32,
) -> Div {
    let mut bar = div()
        .h(px(preview_toolbar_height()))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .px(px(10.0))
        .gap(px(8.0));

    // Left group: icon + filename + format + size.
    bar = bar.child(file_icon(path, 14.0));
    bar = bar.child(
        div()
            .flex()
            .flex_col()
            .gap(px(1.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(file_name.to_string()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(format!(
                        "{:.0}×{:.0}  ·  {}  ·  {}",
                        nat_w, nat_h, format_label, file_size
                    )),
            ),
    );

    bar = bar.child(div().flex_1());

    // Right group: zoom controls (- | 100% | + | Fit) and background toggle
    // (Checker | Dark | Light). The breadcrumb bar owns the [Code | Preview |
    // Split] pill, so it is not shown here for any buffer type.
    bar = bar.child(render_zoom_group(view, cx, theme, state));
    bar = bar.child(render_bg_toggle(view, cx, theme, state));

    bar
}

fn render_zoom_group(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    state: &PreviewState,
) -> Div {
    let mut group = div()
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_secondary));

    group = group.child(icon_button(view, cx, theme, "-", move |v, cx| {
        v.zoom_preview_out(cx);
    }));
    group = group.child(
        div()
            .px(px(6.0))
            .py(px(2.0))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .rounded(gpui::px(4.0))
            .text_xs()
            .text_color(gpui::rgb(theme.fg_secondary))
            .child(format!("{}%", state.zoom_percent())),
    );
    group = group.child(icon_button(view, cx, theme, "+", move |v, cx| {
        v.zoom_preview_in(cx);
    }));
    group = group.child(pill_button(
        view,
        cx,
        theme,
        if state.fit { "Fit" } else { "1:1" },
        true,
        move |v, cx| v.toggle_preview_fit(cx),
    ));
    group
}

fn render_bg_toggle(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    state: &PreviewState,
) -> Div {
    let label = match state.bg {
        BgMode::Checker => "Checker",
        BgMode::Dark => "Dark",
        BgMode::Light => "Light",
    };
    pill_button(view, cx, theme, label, true, move |v, cx| {
        v.cycle_preview_bg(cx)
    })
}
