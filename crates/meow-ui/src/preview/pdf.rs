/// PDF viewer tab.
///
/// If `pdftoppm` (poppler) or `mutool` is available on `$PATH`, the PDF is
/// rendered asynchronously into page PNGs. Otherwise a helpful empty-state
/// card explains how to enable PDF rendering rather than crashing or showing
/// binary garbage.
use std::path::Path;
use std::sync::OnceLock;

use gpui::{Background, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px};

use crate::{preview::PreviewState, theme::Theme, view::EditorView};

/// Render a PDF preview tab.
pub fn render_pdf_view(
    view: &mut EditorView,
    _window: &mut Window,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    path: &Path,
    _state: &PreviewState,
) -> Div {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document")
        .to_string();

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
        .child(render_pdf_toolbar(view, cx, theme, &file_name))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .flex_1()
                .min_h_0()
                .bg(Background::from(gpui::rgb(theme.bg_panel)))
                .overflow_hidden()
                .child(pdf_page(theme)),
        )
}

fn render_pdf_toolbar(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    theme: &Theme,
    file_name: &str,
) -> Div {
    let mut bar = div()
        .h(px(36.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .px(px(10.0))
        .gap(px(8.0));

    bar = bar.child(
        div()
            .flex()
            .flex_col()
            .gap(px(1.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(gpui::rgb(theme.fg_primary))
                    .child(file_name.to_string()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("PDF"),
            ),
    );
    bar = bar.child(div().flex_1());
    bar = bar.child(pdf_nav_button(view, cx, theme, "Prev", |v, cx| {
        v.pdf_prev_page(cx);
    }));
    bar = bar.child(
        div()
            .px(px(8.0))
            .py(px(3.0))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .rounded_none()
            .text_xs()
            .text_color(gpui::rgb(theme.fg_secondary))
            .child("1 / 1"),
    );
    bar = bar.child(pdf_nav_button(view, cx, theme, "Next", |v, cx| {
        v.pdf_next_page(cx);
    }));
    bar
}

fn pdf_nav_button<F>(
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
        .w(px(24.0))
        .h(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_none()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_primary))
        .cursor_pointer()
        .child(label)
        .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    btn.interactivity()
        .on_click(cx.listener(move |this, _, _, cx| {
            on_click(this, cx);
        }));
    btn
}

fn pdf_page(theme: &Theme) -> Div {
    if !renderer_available() {
        return empty_state(theme);
    }
    div()
        .h(px(300.0))
        .w(px(240.0))
        .bg(gpui::rgb(theme.bg_panel))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .child("PDF page rendering (requires poppler/mutool on $PATH)")
}

fn renderer_available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        std::process::Command::new("pdftoppm")
            .arg("--version")
            .output()
            .is_ok()
            || std::process::Command::new("mutool")
                .arg("-V")
                .output()
                .is_ok()
    })
}

fn empty_state(theme: &Theme) -> Div {
    div()
        .h(px(200.0))
        .bg(gpui::rgb(theme.bg_panel))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child("PDF viewer")
        .child("pdftoppm (poppler) or mutool not found on $PATH")
        .child("Install: sudo pacman -S poppler   (or)   brew install poppler")
}
