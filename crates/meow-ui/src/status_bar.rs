use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::Language;
use std::path::Path;

use crate::theme::Theme;

pub const STATUS_BAR_HEIGHT: f32 = 26.0;

/// Bottom status bar: soft mode pill (left), filename + dirty dot +
/// transient status message; right side: showcmd, search match badge,
/// Ln/Col, UTF-8, font size (if zoomed), language badge. Clean `gap`
/// spacing — no harsh `|` pipes.
#[allow(clippy::too_many_arguments)]
pub fn render_status_bar(
    mode_label: &str,
    mode_color: u32,
    filename: &str,
    dirty: bool,
    status_msg: &str,
    search_info: &str,
    line: usize,
    col: usize,
    language: Language,
    font_size: f32,
    theme: &Theme,
) -> Div {
    let language_str = match language {
        Language::Rust => "Rust",
        Language::Toml => "TOML",
        Language::TypeScript => "TypeScript",
        Language::JavaScript => "JavaScript",
        Language::Python => "Python",
        Language::Go => "Go",
        Language::Json => "JSON",
        Language::Markdown => "Markdown",
        Language::PlainText => "Text",
    };

    let file_color = Theme::file_dot_color(Path::new(filename));
    let dirty_dot = if dirty {
        div()
            .w(px(6.0))
            .h(px(6.0))
            .bg(Background::from(gpui::rgb(0xe0af68)))
            .rounded(gpui::px(3.0))
    } else {
        div().w(px(6.0)).h(px(6.0))
    };

    div()
        .h(px(STATUS_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .px(px(12.0))
        .gap(px(14.0))
        .text_sm()
        // Left side: mode pill + file icon + filename + dirty dot + status msg.
        .child(
            div()
                .px(px(8.0))
                .py(px(1.5))
                .bg(Background::from(theme.mode_pill_bg(mode_color)))
                .text_color(gpui::rgb(mode_color))
                .font_weight(FontWeight::BOLD)
                .rounded(gpui::px(6.0))
                .child(mode_label.to_string()),
        )
        .child(
            div()
                .w(px(10.0))
                .h(px(10.0))
                .bg(Background::from(gpui::rgb(file_color)))
                .rounded(gpui::px(2.0)),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.foreground))
                .child(filename.to_string()),
        )
        .child(dirty_dot)
        .child(
            div()
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.sidebar_fg))
                .child(if status_msg.is_empty() {
                    "-".to_string()
                } else {
                    status_msg.to_string()
                }),
        )
        .child(div().flex_1())
        // Right side: search match badge, Ln/Col, UTF-8, font size, language.
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.gutter_fg))
                .child(if search_info.is_empty() {
                    div()
                } else {
                    div().child(search_info.to_string())
                })
                .child(
                    div()
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(format!("Ln {}, Col {}", line, col)),
                )
                .child(div().child("UTF-8"))
                .child(if (font_size - 14.0).abs() > f32::EPSILON {
                    div().child(format!("{:.0}px", font_size))
                } else {
                    div()
                })
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(1.0))
                        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
                        .text_color(gpui::rgb(theme.foreground))
                        .text_size(px(10.0))
                        .rounded(gpui::px(4.0))
                        .child(language_str.to_string()),
                ),
        )
        .flex_shrink_0()
}
