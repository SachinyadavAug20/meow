use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use meow_core::Language;
use std::path::Path;

use crate::icons::git_branch_icon;
use crate::icons::render_file_icon;
use crate::theme::Theme;
use crate::view::EditorView;

pub const STATUS_BAR_HEIGHT: f32 = crate::tokens::STATUS_BAR_H;

/// Bottom status bar: soft mode pill + git branch pill (left), file icon +
/// filename + dirty dot + status message; right side: search match badge,
/// WRAP tag (when soft wrap is on), UTF-8, Ln/Col, scroll %, language badge.
/// Clean `gap` spacing — no harsh `|` pipes.
///
/// On the Home Screen (`is_home = true`): omits the dirty dot and `-`
/// placeholder, shows `[Home]` and the active theme name instead.
///
/// Interactive pills: clicking `WRAP` toggles soft wrap; clicking the theme
/// name opens the live-preview Theme Picker.
#[allow(clippy::too_many_arguments)]
pub fn render_status_bar(
    mode_label: &str,
    mode_color: u32,
    git_branch: Option<&str>,
    wrap: bool,
    filename: &str,
    dirty: bool,
    line: usize,
    col: usize,
    line_count: usize,
    language: Language,
    preview_meta: Option<&str>,
    theme: &Theme,
    cx: &mut Context<EditorView>,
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
    };

    // Left side: mode pill + git branch pill + file icon + filename + dirty dot.
    // No `[Home]` pill and no active-theme-name pill — a clean, quiet strip.
    let mode_dot_color = theme.accent; // always Mint brand dot
    let mut left = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            // Mode pill container: soft #1B202C surface, rounded px(5), with a
            // 6px Mint dot and mode-colored label.
            div()
                .px(px(8.0))
                .py(px(2.0))
                .bg(Background::from(gpui::rgb(theme.bg_hover)))
                .rounded_none()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .bg(Background::from(gpui::rgb(mode_dot_color)))
                        .rounded_none(),
                )
                .child(
                    div()
                        .text_color(gpui::rgb(mode_color))
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(11.0))
                        .child(mode_label.to_string()),
                ),
        )
        .child(git_branch_pill(git_branch, theme));
    if !filename.is_empty() {
        let file_color = theme.file_dot_color(Path::new(filename));
        let dirty_dot = if dirty {
            div()
                .w(px(6.0))
                .h(px(6.0))
                .bg(Background::from(gpui::rgb(theme.tab_dirty)))
                .rounded_none()
        } else {
            div().w(px(6.0)).h(px(6.0))
        };
        left = left
            .child(render_file_icon(filename, 12.0, false, theme).text_color(gpui::rgb(file_color)))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_color(gpui::rgb(theme.foreground))
                    .child(filename.to_string()),
            )
            .child(dirty_dot);
    }

    // Right side: `Ln X, Col Y` • `UTF-8` • `WRAP` (clickable) • `Language`.
    // For non-text preview buffers (Image / SVG / PDF / Binary) this is
    // replaced by clean metadata (e.g. `PNG • 316.3 KB • 100%`).
    let right = match preview_meta {
        Some(meta) => div()
            .flex()
            .items_center()
            .gap(px(14.0))
            .text_size(px(11.0))
            .text_color(gpui::rgb(theme.gutter_fg))
            .child(meta.to_string()),
        None => {
            let wrap_tag = wrap_tag(wrap, theme, cx);
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .text_size(px(11.0))
                .text_color(gpui::rgb(theme.gutter_fg))
                .child(if line_count > 0 {
                    div().child(format!("Ln {}, Col {}", line, col))
                } else {
                    div()
                })
                .child(div().text_color(gpui::rgb(theme.gutter_fg)).child("UTF-8"))
                .child(wrap_tag)
                .child(
                    div()
                        .text_color(gpui::rgb(theme.gutter_fg))
                        .child(language_str.to_string()),
                )
        }
    };

    div()
        .h(px(STATUS_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .min_w_0()
        .overflow_hidden()
        .px(px(10.0))
        .pr(px(12.0))
        .gap(px(10.0))
        .text_size(px(12.0))
        .child(left)
        .child(div().flex_1())
        .child(right)
        .flex_shrink_0()
}

/// Subtle git branch pill (`main` with a git icon), shown when a branch is
/// resolved. Rendered as an empty div when there is no branch.
fn git_branch_pill(branch: Option<&str>, theme: &Theme) -> Div {
    let Some(branch) = branch else {
        return div();
    };
    div()
        .px(px(6.0))
        .py(px(1.5))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .text_color(gpui::rgb(theme.fg_secondary))
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .rounded_none()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(git_branch_icon(12.0, theme.fg_secondary))
        .child(branch.to_string())
}

/// Subtle `WRAP` tag, shown only when soft line wrapping is enabled. Click to
/// toggle soft wrap live.
fn wrap_tag(wrap: bool, theme: &Theme, cx: &mut Context<EditorView>) -> Div {
    if !wrap {
        return div();
    }
    div()
        .text_color(gpui::rgb(theme.accent))
        .text_size(px(11.0))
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
        )
}
