use std::path::Path;

use gpui::{
    Background, Context, Div, FontWeight, ParentElement, Styled, StyledImage, Window, div, px,
};
use meow_core::{PreviewMode, buffer_kind::BufferKind};

use crate::{
    icons::file_icon,
    preview::image_helpers::{format_size, icon_button, pill_button, show_preview},
    preview::{BgMode, PreviewState, preview_toolbar_height},
    theme::Theme,
    view::EditorView,
};

/// Render a raster/SVG image preview tab for an image or PDF buffer.
///
/// Layout: top toolbar (`h(px(36.0))`) + centered scrollable image viewport.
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

    // Background surface depends on the chosen inspect mode (crucial for
    // transparent SVGs/PNGs).
    let bg = match state.bg {
        BgMode::Checker => gpui::rgb(theme.bg_elevated),
        BgMode::Dark => gpui::rgb(0x0f0f0f),
        BgMode::Light => gpui::rgb(0xf5f5f5),
    };

    let image: Div = match state.kind {
        BufferKind::Image | BufferKind::Pdf => {
            let img = if state.fit {
                gpui::img(path.to_path_buf())
                    .w_full()
                    .h_full()
                    .object_fit(gpui::ObjectFit::Cover)
            } else {
                let w = px(320.0 * state.zoom);
                let h = px(240.0 * state.zoom);
                gpui::img(path.to_path_buf())
                    .w(w)
                    .h(h)
                    .object_fit(gpui::ObjectFit::Cover)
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
                    .object_fit(gpui::ObjectFit::Cover)
            } else {
                let w = px(320.0 * state.zoom);
                let h = px(240.0 * state.zoom);
                gpui::img(path.to_path_buf())
                    .w(w)
                    .h(h)
                    .object_fit(gpui::ObjectFit::Cover)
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

    let viewport = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .flex_1()
        .min_h_0()
        .bg(Background::from(bg))
        .overflow_hidden()
        .child(image);

    let toolbar = render_toolbar(
        view,
        cx,
        theme,
        state,
        &file_name,
        format_label,
        &file_size,
        path,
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
) -> Div {
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("svg"))
        .unwrap_or(false);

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
                    .child(format!("{format_label}  ·  {file_size}")),
            ),
    );

    bar = bar.child(div().flex_1());

    // Right group: zoom controls, bg toggle, [Code | Preview] for SVG.
    bar = bar.child(render_zoom_group(view, cx, theme, state));
    bar = bar.child(render_bg_toggle(view, cx, theme, state));

    if is_svg {
        bar = bar.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(pill_button(
                    view,
                    cx,
                    theme,
                    "Code",
                    state.mode == PreviewMode::Code,
                    move |v, cx| v.set_preview_mode(PreviewMode::Code, cx),
                ))
                .child(pill_button(
                    view,
                    cx,
                    theme,
                    "Preview",
                    show_preview(state.mode),
                    move |v, cx| v.cycle_preview_mode(cx),
                )),
        );
    }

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
