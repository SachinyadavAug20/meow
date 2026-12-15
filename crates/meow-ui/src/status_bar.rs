use gpui::{Background, Div, FontWeight, ParentElement, Styled, div, px};
use meow_core::Language;
use std::path::Path;

use crate::theme::Theme;

pub const STATUS_BAR_HEIGHT: f32 = 26.0;

/// Bottom status bar: soft mode pill + git branch pill (left), file icon +
/// filename + dirty dot + status message; right side: search match badge,
/// WRAP tag (when soft wrap is on), UTF-8, Ln/Col, scroll %, language badge.
/// Clean `gap` spacing — no harsh `|` pipes.
#[allow(clippy::too_many_arguments)]
pub fn render_status_bar(
    mode_label: &str,
    mode_color: u32,
    git_branch: Option<&str>,
    wrap: bool,
    filename: &str,
    dirty: bool,
    status_msg: &str,
    search_info: &str,
    line: usize,
    col: usize,
    line_count: usize,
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

    let file_color = theme.file_dot_color(Path::new(filename));
    let dirty_dot = if dirty {
        div()
            .w(px(6.0))
            .h(px(6.0))
            .bg(Background::from(gpui::rgb(theme.tab_dirty)))
            .rounded(gpui::px(3.0))
    } else {
        div().w(px(6.0)).h(px(6.0))
    };

    let scroll_pct = if line_count > 0 {
        (line as f32 / line_count as f32 * 100.0).round() as usize
    } else {
        0
    };

    div()
        .h(px(STATUS_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .px(px(12.0))
        .gap(px(10.0))
        .text_sm()
        // Left side: mode pill + git branch pill + file icon + filename +
        // dirty dot + transient status message.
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
        .child(git_branch_pill(git_branch, theme))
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
        // Right side: search match badge, WRAP tag, UTF-8, Ln/Col, scroll %,
        // language badge.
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
                .child(wrap_tag(wrap, theme))
                .child(
                    div()
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(if line_count == 0 {
                            "Home".to_string()
                        } else {
                            format!("Ln {}, Col {}", line, col)
                        }),
                )
                .child(
                    div()
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(if line_count == 0 {
                            "".to_string()
                        } else {
                            format!("{scroll_pct}%")
                        }),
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

/// Subtle git branch pill (`main` with a `git` icon), shown when a branch is
/// resolved. Rendered as an empty div when there is no branch.
fn git_branch_pill(branch: Option<&str>, theme: &Theme) -> Div {
    let Some(branch) = branch else {
        return div();
    };
    div()
        .px(px(8.0))
        .py(px(1.5))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_color(gpui::rgb(theme.gutter_fg))
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .rounded(gpui::px(6.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .child("git")
        .child(branch.to_string())
}

/// Subtle `WRAP` tag, shown only when soft line wrapping is enabled.
fn wrap_tag(wrap: bool, theme: &Theme) -> Div {
    if !wrap {
        return div();
    }
    div()
        .px(px(6.0))
        .py(px(1.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .text_color(gpui::rgb(theme.accent))
        .text_size(px(10.0))
        .font_weight(FontWeight::BOLD)
        .rounded(gpui::px(4.0))
        .child("WRAP")
}
