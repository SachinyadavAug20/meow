use gpui::{Background, Context, Div, ParentElement, Styled, div, px};

use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, TEXT_CHROME};
use crate::view::EditorView;

use crate::status_bar_cells::{
    language_label, status_cursor_cell, status_diagnostic_cell, status_file_cell,
    status_git_branch_cell, status_language_cell, status_mode_cell, status_preview_meta_cell,
    status_server_cell, status_wrap_cell,
};
use crate::status_bar_encoding::{
    status_encoding_cell, status_indent_cell, status_line_ending_cell,
};
use meow_core::indent_detection::IndentStyle;

pub const STATUS_BAR_HEIGHT: f32 = crate::tokens::STATUS_BAR_H;

/// Bottom status bar: full-height 26px grid bar with uniform left/right cells
/// separated by 1px hairlines. No outer horizontal padding — cells run
/// edge-to-edge (`x = 0` to `x = window_width`) with zero dead space.
///
/// Left segments (flush left): mode pill → git branch → active file.
/// Right segments (flush right): cursor position → encoding → wrap → language.
///
/// Every cell is `h_full()` with vertically centered content so nothing is
/// clipped or uneven in dark or light themes.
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
    language: meow_core::Language,
    preview_meta: Option<&str>,
    errors: usize,
    warnings: usize,
    server_name: Option<&str>,
    status_message: Option<&str>,
    line_ending: &'static str,
    indent_style: IndentStyle,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let language_str = language_label(language);

    // ┌─────────────────────────────────────────────────────────────────┐
    // │ Left segments — mode pill → git branch → active file → status   │
    // └─────────────────────────────────────────────────────────────────┘
    // No `.gap(px(8.0))` — cells are separated by crisp 1px vertical hairlines
    // instead of arbitrary gaps, so the grid reads as one continuous flush bar.
    let mut left = div().flex().items_center();

    // Mode cell: flush at x = 0, full height, with right hairline separator.
    left = left.child(status_mode_cell(mode_label, mode_color, theme));

    // Status message cell: transient blame / hunk messages.
    // Suppressed on the Home Screen (filename empty) to avoid phantom messages.
    if let Some(msg) = status_message
        && !filename.is_empty()
    {
        left = left.child(
            div()
                .h_full()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .px(px(CELL_PAD_X))
                .pr(px(CELL_PAD_X))
                .flex()
                .items_center()
                .flex_shrink_0()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(theme.fg_primary))
                .child(msg.to_string()),
        );
        if git_branch.is_some() || !filename.is_empty() {
            left = left.child(separator(theme));
        }
    }

    // Separator hairline between mode and git branch. Skip when a status
    // message already emitted one (avoids a double separator).
    if git_branch.is_some() && status_message.is_none() {
        left = left.child(separator(theme));
    }

    // Git branch cell: shown whenever git_branch is Some, across all modes.
    if let Some(branch) = git_branch {
        left = left.child(status_git_branch_cell(branch, theme, cx));
    }

    // Active file cell: shown when a buffer is open.
    if !filename.is_empty() {
        if git_branch.is_some() {
            left = left.child(separator(theme));
        }
        left = left.child(status_file_cell(filename, dirty, theme));
    }

    // ┌─────────────────────────────────────────────────────────────────┐
    // │ Right segments — cursor, encoding, wrap, language               │
    // └─────────────────────────────────────────────────────────────────┘
    let mut right: Vec<Div> = Vec::new();

    // For non-text preview buffers (image / SVG / PDF / binary), show the
    // preview metadata instead of the per-cell metrics.
    if let Some(meta) = preview_meta {
        right.push(status_preview_meta_cell(meta, theme));
    } else if line_count > 0 {
        // Only render cursor/encoding/wrap/language cells when a buffer is
        // active. On the Home Screen (no buffer), these would show bogus
        // "UTF-8 | WRAP | Text" metadata.
        right.push(status_cursor_cell(line, col, line_count, theme));
        right.push(status_encoding_cell(theme));
        right.push(status_line_ending_cell(line_ending, theme));
        right.push(status_indent_cell(indent_style, cx, theme));
        // Always render WRAP / NOWRAP cell — muted when wrap is off — so the
        // toggle never disappears when turning wrap off.
        right.push(status_wrap_cell(cx, theme, wrap));
        if errors > 0 || warnings > 0 {
            right.push(status_diagnostic_cell(errors, warnings, theme));
        }
        if let Some(server) = server_name {
            right.push(status_server_cell(server, theme));
        }
        right.push(status_language_cell(language_str, theme));
    }

    div()
        .h(px(STATUS_BAR_HEIGHT))
        .w_full()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_t_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .flex()
        .items_center()
        .justify_between()
        .min_w_0()
        .overflow_hidden()
        .text_size(px(TEXT_CHROME))
        .child(left)
        .child(div().flex_1())
        .child(div().flex().items_center().children(right))
        .flex_shrink_0()
}

/// A 1px vertical separator hairline between left status-bar cells.
fn separator(theme: &Theme) -> Div {
    div()
        .w(px(1.0))
        .h_full()
        .bg(Background::from(gpui::rgb(theme.border_subtle)))
}
