/// Binary / unknown non-text file inspector card.
///
/// Shows file size, detected format from magic bytes, and a hex + ASCII dump
/// of the first 512 bytes, plus an "Open as Text" button.
use std::path::Path;

use gpui::{
    Background, Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::{
    preview::{PreviewState, binary_dump},
    theme::Theme,
    tokens::TEXT_CHROME,
    view::EditorView,
};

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
    let size = crate::preview::image_helpers::cached_file_size(path).unwrap_or(0);
    let format = binary_dump::detect_format(path);

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .overflow_hidden()
        .child(
            div()
                .id("bin-preview-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&view.preview_scroll_handle)
                .bg(Background::from(gpui::rgb(theme.bg_editor)))
                .child(
                    div()
                        .max_w(px(720.0))
                        .mx_auto()
                        .px(px(24.0))
                        .py(px(16.0))
                        // Framed binary card: border_subtle hairline + bg_panel
                        // surface so the hex viewer reads as a clean instrument
                        // rather than floating text.
                        .child(
                            div()
                                .border_1()
                                .border_color(gpui::rgb(theme.border_subtle))
                                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                                .rounded_none()
                                .overflow_hidden()
                                .child(
                                    // Header bar inside the same 820px column as the hex
                                    // dump, so left/right edges align pixel-for-pixel.
                                    div()
                                        .px(px(14.0))
                                        .py(px(10.0))
                                        .border_b_1()
                                        .border_color(gpui::rgb(theme.border_subtle))
                                        .flex()
                                        .items_center()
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
                                                        .child(format!(
                                                            "{format}  ·  {}",
                                                            binary_dump::format_size(size)
                                                        )),
                                                ),
                                        )
                                        .child(div().flex_1())
                                        .child(open_as_text_button(view, cx, theme, path)),
                                )
                                .child(binary_dump::binary_header(theme))
                                .child(
                                    div()
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .child(binary_dump::hex_dump(path, theme)),
                                ),
                        ),
                ),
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
        .h(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .px(px(10.0))
        .rounded_none()
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_CHROME))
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
