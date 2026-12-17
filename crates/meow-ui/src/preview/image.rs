use std::path::Path;

use gpui::prelude::FluentBuilder;
use gpui::{
    Background, Context, Div, FontWeight, ObjectFit, ParentElement, Styled, StyledImage, Window,
    div, px,
};
use meow_core::buffer_kind::BufferKind;

use crate::{
    icons::file_icon,
    preview::image_helpers::{
        CHECKER_DARK, format_size, icon_button, natural_dimensions, pill_button,
        render_checkerboard,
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
pub fn render_image_view(
    view: &mut EditorView,
    window: &mut Window,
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

    // Viewport dimensions used to size the transparency checkerboard so it
    // exactly fills the image stage (below the toolbar).
    let win_bounds = window.bounds();
    let view_w = win_bounds.size.width.to_f64() as f32;
    let view_h = (win_bounds.size.height.to_f64() as f32 - preview_toolbar_height()).max(100.0);

    // Background surface depends on the chosen inspect mode (crucial for
    // transparent SVGs/PNGs).
    let bg = match state.bg {
        BgMode::Checker => gpui::rgb(CHECKER_DARK),
        BgMode::Dark => gpui::rgb(0x0f0f0f),
        BgMode::Light => gpui::rgb(0xf5f5f5),
    };

    let image: Div = match state.kind {
        BufferKind::Image | BufferKind::Pdf => {
            let img = if state.fit {
                gpui::img(path.to_path_buf())
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Contain)
            } else {
                let w = px(nat_w * state.zoom);
                let h = px(nat_h * state.zoom);
                gpui::img(path.to_path_buf())
                    .w(w)
                    .h(h)
                    .object_fit(ObjectFit::Contain)
            };
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .child(img)
        }
        _ => {
            // SVG is rasterized to PNG by `MeowAssets` (via `resvg`/`tiny-skia`)
            // so `gpui::img()` can decode it like any other raster image.
            let img = if state.fit {
                gpui::img(path.to_path_buf())
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Contain)
            } else {
                let w = px(nat_w * state.zoom);
                let h = px(nat_h * state.zoom);
                gpui::img(path.to_path_buf())
                    .w(w)
                    .h(h)
                    .object_fit(ObjectFit::Contain)
            };
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .child(img)
        }
    };

    // Image stage: centered image with breathing-room padding so `Fit` mode
    // never rams the image flush against the toolbar or status bar. A
    // transparency checkerboard fills the stage behind the image when the
    // Checker background is selected.
    let stage = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .p(px(28.0))
        .child(image);

    let viewport = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .bg(Background::from(bg))
        .overflow_hidden()
        .when(state.bg == BgMode::Checker, |this| {
            this.child(render_checkerboard(view_w, view_h))
        })
        .child(stage);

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
