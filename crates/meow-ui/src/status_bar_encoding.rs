//! Line-ending and encoding status-bar cells.
//!
//! Pure-Rust helpers for detecting and rendering line-ending (LF / CRLF)
//! status in the bottom status bar.

use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, TEXT_CHROME};
use crate::view::EditorView;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};
use meow_core::Language;
use meow_core::indent_detection::IndentStyle;

pub(crate) fn language_label(language: Language) -> &'static str {
    match language {
        Language::Rust => "Rust",
        Language::Toml => "TOML",
        Language::TypeScript => "TypeScript",
        Language::JavaScript => "JavaScript",
        Language::Python => "Python",
        Language::Go => "Go",
        Language::Json => "JSON",
        Language::Markdown => "Markdown",
        Language::PlainText => "Text",
        Language::Html => "HTML",
        Language::Css => "CSS",
        Language::Scss => "SCSS",
        Language::Xml => "XML",
        Language::Vue => "Vue",
        Language::Svelte => "Svelte",
        Language::C => "C",
        Language::Cpp => "C++",
        Language::CSharp => "C#",
        Language::Java => "Java",
        Language::Kotlin => "Kotlin",
        Language::Swift => "Swift",
        Language::Zig => "Zig",
        Language::Dart => "Dart",
        Language::Scala => "Scala",
        Language::Ruby => "Ruby",
        Language::Php => "PHP",
        Language::Lua => "Lua",
        Language::Elixir => "Elixir",
        Language::Haskell => "Haskell",
        Language::R => "R",
        Language::Julia => "Julia",
        Language::Sql => "SQL",
        Language::Yaml => "YAML",
        Language::Shell => "Bash",
        Language::Dockerfile => "Dockerfile",
        Language::Makefile => "Makefile",
        Language::Nix => "Nix",
        Language::Terraform => "Terraform",
        Language::Graphql => "GraphQL",
        Language::Env => "Env",
        Language::Wasm => "Wasm",
        Language::Diff => "Diff",
    }
}

/// Detect the dominant line ending in `text`: `"CRLF"` if `\r\n` dominates,
/// otherwise `"LF"`.
pub(crate) fn detect_line_ending(text: &str) -> &'static str {
    let crlf = text.matches("\r\n").count();
    let lf = text.matches('\n').count().saturating_sub(crlf);
    if crlf > lf { "CRLF" } else { "LF" }
}

/// Line-ending status bar cell showing `LF` / `CRLF`.
pub(crate) fn status_line_ending_cell(ending: &'static str, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::MEDIUM)
                .child(ending),
        )
}

/// Encoding status bar cell showing `UTF-8`.
pub(crate) fn status_encoding_cell(theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_muted))
                .text_size(px(TEXT_CHROME))
                .child("UTF-8"),
        )
}

/// Indentation status bar cell showing `Spaces: 4` / `Tabs: 4`.
/// Clicking cycles `Spaces(4) -> Spaces(2) -> Tabs(4)`.
pub(crate) fn status_indent_cell(
    indent_style: IndentStyle,
    cx: &mut Context<EditorView>,
    theme: &Theme,
) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .cursor_pointer()
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::MEDIUM)
                .child(indent_style.status_label()),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.indent_style = this.indent_style.cycle();
                mut_cx.notify();
            }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_crlf() {
        assert_eq!(detect_line_ending("line1\r\nline2\r\n"), "CRLF");
        assert_eq!(detect_line_ending("a\r\nb\r\nc\r\n"), "CRLF");
    }

    #[test]
    fn detect_lf() {
        assert_eq!(detect_line_ending("line1\nline2\n"), "LF");
        assert_eq!(detect_line_ending("a\nb\nc\n"), "LF");
    }

    #[test]
    fn detect_empty() {
        assert_eq!(detect_line_ending(""), "LF");
    }

    #[test]
    fn detect_mixed_crlf_dominant() {
        // More CRLF than lone LF -> CRLF
        assert_eq!(detect_line_ending("a\r\nb\r\nc\n"), "CRLF");
    }
}
