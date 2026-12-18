use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Bounds, Context, Div, InteractiveElement, ObjectFit, ParentElement, Pixels, Point,
    Size, Stateful, StatefulInteractiveElement, Styled, StyledImage, Window, canvas, div, fill, px,
};

use crate::{
    preview::image_helpers::{
        CHECKER_DARK, CHECKER_LIGHT, CHECKER_LIGHT_MODE, CHECKER_TILE, format_size, icon_button,
        natural_dimensions, pill_button,
    },
    preview::{BgMode, PreviewState},
    theme::Theme,
    tokens::RADIUS_LG,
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
    let _file_name = path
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
            .flex_shrink_0()
    } else {
        let w = px(nat_w * state.zoom);
        let h = px(nat_h * state.zoom);
        gpui::img(path.to_path_buf())
            .w(w)
            .h(h)
            .object_fit(ObjectFit::Contain)
            .flex_shrink_0()
    };

    // Scroll handle for the preview viewport (persisted on `EditorView`,
    // reset to top on buffer switch). Cloned so the builder can hold a shared
    // reference.
    let preview_scroll = view.preview_scroll_handle.clone();

    // Centering wrapper: holds the image dead-center when smaller than the
    // viewport (`min_w_full().min_h_full()` + flex centering), and grows to the
    // zoomed image size when larger so `overflow_scroll()` can pan it.
    let image_wrapper = div()
        .min_w_full()
        .min_h_full()
        .p(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .child(img);

    // Scrollable image layer: the viewport that pans the zoomed image.
    let scroll_layer = div()
        .id("image-preview-scroll")
        .size_full()
        .overflow_scroll()
        .track_scroll(&preview_scroll)
        .child(image_wrapper);

    // Image stage: the viewport behind the scroll layer. The background color
    // is set by stage_bg; when `BgMode::Checker` a `gpui::canvas` painted
    // `.absolute().inset_0()` draws the checkerboard tiles with zero layout
    // impact (it never pushes or shifts the image, and never intercepts
    // clicks — wheel events pass through to the scroll layer).
    let viewport = div()
        .relative()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .size_full()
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
                .inset_0()
                .size_full(),
            )
        })
        .child(scroll_layer);

    // Floating bottom-right control pill: metadata + zoom + background toggle,
    // anchored over the viewport so it never collides with the image.
    let control_pill = div()
        .absolute()
        .bottom(px(16.0))
        .right(px(16.0))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(RADIUS_LG))
        .px(px(10.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_secondary))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(div().text_color(gpui::rgb(theme.fg_muted)).child(format!(
            "{:.0}×{:.0}  •  {}  •  {}",
            nat_w, nat_h, format_label, file_size
        )))
        .child(
            div()
                .w(px(1.0))
                .h(px(12.0))
                .bg(Background::from(gpui::rgb(theme.border_subtle))),
        )
        .child(render_zoom_group(view, cx, theme, state))
        .child(render_bg_toggle(view, cx, theme, state));

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .h_full()
        .w_full()
        .child(viewport.child(control_pill))
}

/// Paint the 16×16 transparency checkerboard tiles inside `bounds` using the
/// low-level `window.paint_quad` API. Zero flex layout impact.
fn paint_checkerboard(window: &mut Window, bounds: Bounds<Pixels>) {
    let width = bounds.size.width.to_f64() as f32;
    let height = bounds.size.height.to_f64() as f32;
    let cols = (width / CHECKER_TILE).ceil().max(1.0) as usize;
    let rows = (height / CHECKER_TILE).ceil().max(1.0) as usize;
    for r in 0..rows {
        for c in 0..cols {
            let light = (r + c) % 2 == 0;
            let color = if light { CHECKER_LIGHT } else { CHECKER_DARK };
            let x = c as f32 * CHECKER_TILE;
            let y = r as f32 * CHECKER_TILE;
            // Clip the last tile in each row/column so it never paints past the
            // canvas's right/bottom edge (no partial tiles bleeding outside).
            let tile_w = (x + CHECKER_TILE).min(width) - x;
            let tile_h = (y + CHECKER_TILE).min(height) - y;
            let tile_bounds =
                Bounds::new(Point::new(px(x), px(y)), Size::new(px(tile_w), px(tile_h)));
            window.paint_quad(fill(tile_bounds, Background::from(gpui::rgb(color))));
        }
    }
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
    // Fit toggle: highlighted (bg_active + accent text) when fit mode is on.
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
            .bg(Background::from(gpui::rgb(theme.bg_active)))
            .text_color(gpui::rgb(theme.accent))
    } else {
        fit_btn
    };
    group = group.child(fit_btn);
    group
}

fn render_bg_toggle(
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
