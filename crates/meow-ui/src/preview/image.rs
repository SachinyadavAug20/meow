use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Bounds, Context, Div, InteractiveElement, ObjectFit, ParentElement, Pixels, Point,
    Size, StatefulInteractiveElement, Styled, StyledImage, Window, canvas, div, fill, px,
};

use crate::{
    preview::image_helpers::{
        CHECKER_DARK, CHECKER_LIGHT, CHECKER_LIGHT_MODE, CHECKER_TILE, format_size,
        natural_dimensions, render_bg_toggle, render_zoom_group,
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
///
/// Centering behavior:
/// - If the image fits inside the viewport (Fit mode, or small images like the
///   140×140 logo), it renders dead-center inside a non-scrolling
///   `div().size_full().flex().items_center().justify_center().p(px(32.0))`.
/// - If the image is larger than the viewport (zoomed in, or large photo at
///   100%), it renders inside a scrolling container with an inner wrapper using
///   explicit pixel minimums so the image stays centered along any axis smaller
///   than the viewport while scrolling along any axis larger than it.
pub fn render_image_view(
    view: &mut EditorView,
    window: &mut Window,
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

    // Compute the inner viewport size from the window bounds minus chrome so we
    // can decide whether the image fits dead-center or needs a scroll layer.
    let bounds = window.bounds();
    let viewport_w = bounds.size.width.to_f64() as f32;
    let viewport_h = bounds.size.height.to_f64() as f32;

    // Background surface depends on the chosen inspect mode. For `Checker` the
    // canvas paints the tile grid over this base color. `Dark` uses the editor
    // surface so images float seamlessly on the canvas; `Light` is a soft
    // off-white.
    let stage_bg = match state.bg {
        BgMode::Dark => gpui::rgb(theme.bg_editor), // #10131B Meow Midnight
        BgMode::Light => gpui::rgb(CHECKER_LIGHT_MODE), // #F1F5F9
        BgMode::Checker => gpui::rgb(CHECKER_DARK), // #1A1E28 base, tiled over
    };

    // Scroll handle for the preview viewport (persisted on `EditorView`,
    // reset to top on buffer switch). Cloned so the builder can hold a shared
    // reference.
    let preview_scroll = view.preview_scroll_handle.clone();

    // Determine whether the image fits inside the viewport. In Fit mode, or for
    // small images (like the 140×140 logo) at 100%, the image always renders
    // dead-center in a non-scrolling container. When zoomed in beyond the
    // viewport, we scroll.
    let scaled_w = nat_w * if state.fit { 1.0 } else { state.zoom };
    let scaled_h = nat_h * if state.fit { 1.0 } else { state.zoom };
    let fits_viewport =
        state.fit || (scaled_w + 64.0 <= viewport_w && scaled_h + 64.0 <= viewport_h);

    // Build the `gpui::img` element inside each branch so it isn't moved
    // twice (Img is not Clone). Never cropped: `ObjectFit::Contain` everywhere.
    let make_img = |fit: bool| {
        if fit {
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
        }
    };

    // Image stage: the viewport behind the scroll layer. The background color
    // is set by stage_bg; when `BgMode::Checker` a `gpui::canvas` painted
    // `.absolute().inset_0()` draws the checkerboard tiles with zero layout
    // impact (it never pushes or shifts the image, and never intercepts
    // clicks — wheel events pass through to the scroll layer).
    let viewport = if fits_viewport {
        // Image fits: render dead-center in a non-scrolling flex container.
        let img = make_img(true);
        let image_wrapper = div()
            .min_w_full()
            .min_h_full()
            .p(px(32.0))
            .flex()
            .items_center()
            .justify_center()
            .child(img);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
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
            .child(image_wrapper)
    } else {
        // Image larger than viewport: scrollable layer with an inner wrapper
        // using explicit pixel minimums so the image stays centered along any
        // axis smaller than the viewport while scrolling along any axis larger.
        let img = make_img(false);
        div()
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
            .child(
                div()
                    .id("image-preview-scroll")
                    .size_full()
                    .overflow_scroll()
                    .track_scroll(&preview_scroll)
                    .child(
                        div()
                            .min_w(px(viewport_w))
                            .min_h(px(viewport_h))
                            .p(px(32.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(img),
                    ),
            )
    };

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
        .child(
            div()
                .w(px(1.0))
                .h(px(14.0))
                .bg(Background::from(gpui::rgb(theme.border_subtle))),
        )
        .child(render_bg_toggle(view, cx, theme, state));

    div()
        .relative()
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
