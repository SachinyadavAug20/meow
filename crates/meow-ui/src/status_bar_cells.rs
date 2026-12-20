use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use meow_core::Language;
use std::path::Path;

use crate::icons::git_branch_icon;
use crate::icons::render_file_icon;
use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, ICON_SM, TEXT_CHROME};
use crate::view::EditorView;

/// Human-readable label for a [`Language`].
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
    }
}

/// Left mode cell: full-height, flush at x = 0, subtle hover-tinted background,
/// 6×6 square indicator, bold uppercase mode text, right hairline separator.
pub(crate) fn status_mode_cell(mode_label: &str, mode_color: u32, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .gap(px(6.0))
        .flex()
        .items_center()
        .bg(Background::from(gpui::rgb(theme.bg_hover)))
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .bg(Background::from(gpui::rgb(mode_color)))
                .rounded_none()
                .flex_shrink_0(),
        )
        .child(
            div()
                .text_color(gpui::rgb(mode_color))
                .font_weight(FontWeight::BOLD)
                .text_size(px(TEXT_CHROME))
                .child(mode_label.to_uppercase()),
        )
}

/// Left git branch cell: shown whenever a branch is resolved, across all
/// modes. File icon at ICON_SM inside a centered 12×12 box, right hairline
/// separator.
pub(crate) fn status_git_branch_cell(branch: &str, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .gap(px(5.0))
        .flex()
        .items_center()
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .w(px(ICON_SM))
                .h(px(ICON_SM))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(git_branch_icon(ICON_SM, theme.fg_secondary)),
        )
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::MEDIUM)
                .child(branch.to_string()),
        )
}

/// Left active file cell: file icon + ellipsized filename + dirty dot.
/// The dirty dot renders ONLY when `is_dirty == true` — no empty 6×6
/// spacer when the file is clean.
pub(crate) fn status_file_cell(filename: &str, dirty: bool, theme: &Theme) -> Div {
    let file_color = theme.file_dot_color(Path::new(filename));
    let mut el = div()
        .h_full()
        .px(px(CELL_PAD_X))
        .gap(px(6.0))
        .flex()
        .items_center()
        .min_w_0()
        .flex_1()
        .child(
            render_file_icon(filename, ICON_SM, false, theme)
                .text_color(gpui::rgb(file_color))
                .flex_shrink_0(),
        )
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_color(gpui::rgb(theme.fg_primary))
                .text_size(px(TEXT_CHROME))
                .child(filename.to_string()),
        );
    if dirty {
        el = el.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .bg(Background::from(gpui::rgb(theme.tab_dirty)))
                .rounded_none()
                .flex_shrink_0(),
        );
    }
    el
}

/// Right cursor-position cell (`Ln X, Col Y`). Uses tabular monospace width
/// so cursor movement doesn't jitter neighboring cells.
pub(crate) fn status_cursor_cell(line: usize, col: usize, line_count: usize, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .min_w(px(76.0))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .font_family(theme.code_font.clone())
                .child(if line_count > 0 {
                    format!("Ln {}, Col {}", line, col)
                } else {
                    String::new()
                }),
        )
}

/// Right encoding cell (`UTF-8`).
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

/// Right wrap indicator cell (`WRAP`, clickable). Only rendered when wrap is on.
pub(crate) fn status_wrap_cell(cx: &mut Context<EditorView>, theme: &Theme) -> Div {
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
                .text_color(gpui::rgb(theme.accent))
                .text_size(px(TEXT_CHROME))
                .font_weight(FontWeight::BOLD)
                .cursor_pointer()
                .hover(|s| s.text_color(gpui::rgb(theme.fg_primary)))
                .child("WRAP")
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.session.workspace.wrap = !this.session.workspace.wrap;
                        cx.notify();
                        cx.stop_propagation();
                    }),
                ),
        )
}

/// Right diagnostic counts cell (`E:2 W:1`), shown only when non-zero. Error
/// count renders in `theme.error`, warnings in `theme.warning`.
pub(crate) fn status_diagnostic_cell(errors: usize, warnings: usize, theme: &Theme) -> Div {
    if errors == 0 && warnings == 0 {
        return div();
    }
    let mut parts: Vec<Div> = Vec::new();
    if errors > 0 {
        parts.push(
            div()
                .text_color(gpui::rgb(theme.error))
                .text_size(px(TEXT_CHROME))
                .child(format!("E:{}", errors)),
        );
    }
    if warnings > 0 {
        parts.push(
            div()
                .text_color(gpui::rgb(theme.warning))
                .text_size(px(TEXT_CHROME))
                .child(format!("W:{}", warnings)),
        );
    }
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .children(parts)
}

/// Right server name cell (`· rust-analyzer`), shown only when an LSP server
/// is active for the current language.
pub(crate) fn status_server_cell(server_name: &str, theme: &Theme) -> Div {
    if server_name.is_empty() {
        return div();
    }
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .pr(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_muted))
                .text_size(px(TEXT_CHROME))
                .child(format!("· {server_name}")),
        )
}

/// Right language / file type cell (rightmost, gets `pr(CELL_PAD_X)`).
pub(crate) fn status_language_cell(language_str: &str, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .pr(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .child(
            div()
                .text_color(gpui::rgb(theme.fg_secondary))
                .text_size(px(TEXT_CHROME))
                .child(language_str.to_string()),
        )
}

/// Right preview-metadata cell (image / SVG / PDF / binary), shown instead of
/// the per-cell metrics for non-text preview buffers. Uses uniform ` · `
/// separators.
pub(crate) fn status_preview_meta_cell(meta: &str, theme: &Theme) -> Div {
    div()
        .h_full()
        .px(px(CELL_PAD_X))
        .pr(px(CELL_PAD_X))
        .flex()
        .items_center()
        .flex_shrink_0()
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_secondary))
        .child(meta.to_string())
}
