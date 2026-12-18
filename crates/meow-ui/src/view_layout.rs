use gpui::{Background, Context, Div, ParentElement, ScrollHandle, Styled, div, px};
use meow_core::{Buffer, Mode, Position};
use meow_engine::explorer::FileExplorer;
use meow_engine::workspace::Workspace;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::{
    activity_rail, breadcrumb, home_screen, sidebar, status_bar, theme::Theme, view::EditorView,
};

/// Which rail destination is active, derived from the vim mode.
pub fn rail_active(mode: &Mode) -> Option<activity_rail::RailDest> {
    match mode {
        Mode::FileExplorer => Some(activity_rail::RailDest::Explorer),
        Mode::LiveGrep => Some(activity_rail::RailDest::LiveGrep),
        Mode::FilePicker => Some(activity_rail::RailDest::FileFinder),
        _ => None,
    }
}

/// Floating explorer panel (collapsible sibling of the main panel).
pub fn explorer_panel(
    workspace: &Workspace,
    explorer: Option<&FileExplorer>,
    git_status: &meow_engine::git_status::GitStatus,
    theme: &Theme,
    scroll_handle: &ScrollHandle,
    cx: &mut Context<EditorView>,
) -> Div {
    div()
        .w(px(sidebar::SIDEBAR_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        // Directional dividers only: the left edge abuts the activity rail's
        // `border_r_1` divider, so we don't double up. Top/right/bottom are the
        // panel's outer edges.
        .border_t_1()
        .border_r_1()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(sidebar::render_sidebar(
            workspace,
            explorer,
            git_status,
            theme,
            scroll_handle,
            cx,
        ))
}

/// Main workspace floating panel: tabs + breadcrumb + content + status bar.
///
/// `content` is the editor canvas (Code mode) or a rich preview
/// (Preview/Split mode for Markdown/Mermaid, or the image/PDF/binary view).
/// Every file type renders inside this same unified panel so the Tab Bar and
/// Status Bar are never hidden.
#[allow(clippy::too_many_arguments)]
pub fn main_panel(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    tabs: Div,
    content: Div,
    filename: &str,
    dirty: bool,
    line: usize,
    col: usize,
    line_count: usize,
    language: meow_core::Language,
    mode_label: &str,
    mode_color: u32,
    preview_meta: Option<&str>,
) -> Div {
    div()
        .flex()
        .flex_1()
        .flex_col()
        .min_w(px(0.0))
        .min_h_0()
        .h_full()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        // Directional dividers only: the left edge abuts the explorer/rail
        // `border_r_1` divider, so we don't double up. Top/right/bottom are the
        // panel's outer edges.
        .border_t_1()
        .border_r_1()
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(tabs.flex_shrink_0())
        .child(breadcrumb::render_breadcrumb(workspace, theme, cx).flex_shrink_0())
        .child(content)
        .child(status_bar::render_status_bar(
            mode_label,
            mode_color,
            workspace.git_branch.as_deref(),
            workspace.wrap,
            filename,
            dirty,
            line,
            col,
            line_count,
            language,
            preview_meta,
            theme,
            cx,
        ))
}

/// Compute the search match count annotation `[current/total]` for the status
/// bar. Returns `None` when there are no matches.
///
/// Scans the buffer line-by-line via `buf.line_str(i)` instead of cloning the
/// whole file into a `Vec<String>`, so an active search never pays a
/// full-file allocation on every render frame.
pub fn search_match_info(
    buf: &Buffer,
    line_count: usize,
    pattern: &str,
    cursor: Position,
) -> Option<String> {
    // No active search → nothing to annotate. Also guards against an empty
    // pattern, which `find_from` would otherwise match at every offset.
    if pattern.is_empty() {
        return None;
    }
    let case_sensitive = smart_case(pattern);
    let pat_len = pattern.chars().count();
    let mut total = 0usize;
    let mut current_idx = 0usize;
    for line in 0..line_count {
        let line_str = buf.line_str(line).unwrap_or_default();
        let mut start = 0;
        while let Some(col) = find_from(&line_str, pattern, start, case_sensitive) {
            total += 1;
            let end = col + pat_len;
            if current_idx == 0 && line == cursor.line && cursor.col >= col && cursor.col < end {
                current_idx = total;
            }
            start = end;
        }
    }
    if total > 0 && current_idx == 0 {
        current_idx = 1;
    }
    if total > 0 {
        Some(format!(" [{current_idx}/{total}]"))
    } else {
        None
    }
}

/// Home Screen panel shown inside the Main Workspace Panel when no buffer is
/// active. Fills the main panel edge-to-edge (zero fixed width, zero black
/// void). The home content is centered; the status bar sits at the bottom and
/// always spans 100% of the Main Panel width (`flex_shrink_0`, never inside an
/// `items_center()` container that would shrink it).
pub fn home_panel(workspace: &Workspace, theme: &Theme, cx: &mut Context<EditorView>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .h_full()
        .min_h_0()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .child(
            // Centered home content that fills the available height.
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(home_screen::render_home_screen(workspace, theme, cx)),
        )
        .child(
            // Status bar: always full width of the Main Panel, pinned to the
            // bottom, never shrunk or centered.
            status_bar::render_status_bar(
                "NORMAL",
                theme.mode_normal,
                workspace.git_branch.as_deref(),
                workspace.wrap,
                "",
                false,
                0,
                0,
                0,
                meow_core::Language::PlainText,
                None,
                theme,
                cx,
            )
            .flex_shrink_0(),
        )
}
