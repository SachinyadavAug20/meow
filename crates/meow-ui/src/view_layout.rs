use gpui::{Background, Context, Div, ParentElement, Styled, UniformListScrollHandle, div, px};
use meow_core::{Buffer, Mode, Position};
use meow_engine::explorer::FileExplorer;
use meow_engine::workspace::Workspace;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::{
    activity_rail, breadcrumb::breadcrumbs_bar, home_screen, sidebar, theme::Theme,
    view::EditorView,
};

/// Which rail destination is active, derived from the vim mode plus workspace
/// state (sidebar open, whether the active buffer is the Tutor buffer).
/// Returns `None` when no rail button should be highlighted.
pub fn rail_active(
    mode: &Mode,
    sidebar_open: bool,
    outline_open: bool,
    is_tutor_buffer: bool,
    git_sidebar_open: bool,
) -> Option<activity_rail::RailDest> {
    // Outline takes priority for the rail highlight when its panel is open.
    if outline_open {
        return Some(activity_rail::RailDest::Outline);
    }
    // Explorer is active when the sidebar is open OR we're in FileExplorer mode.
    if sidebar_open || matches!(mode, Mode::FileExplorer) {
        return Some(activity_rail::RailDest::Explorer);
    }
    // Git sidebar takes priority for the rail highlight.
    if git_sidebar_open {
        return Some(activity_rail::RailDest::Git);
    }
    match mode {
        Mode::LiveGrep => Some(activity_rail::RailDest::LiveGrep),
        Mode::FilePicker => Some(activity_rail::RailDest::FileFinder),
        // Tutor is active ONLY when the active buffer is the Tutor buffer
        // (titled "Tutor"), not merely whenever any buffer is open.
        _ if is_tutor_buffer => Some(activity_rail::RailDest::Tutor),
        _ => None,
    }
}

/// Floating explorer panel (collapsible sibling of the main panel).
#[allow(clippy::too_many_arguments)]
pub fn explorer_panel(
    sidebar_width: f32,
    workspace: &Workspace,
    explorer: Option<&FileExplorer>,
    git_status: &meow_engine::git_status::GitStatus,
    theme: &Theme,
    scroll_handle: &UniformListScrollHandle,
    hovered_sidebar_btn: Option<&'static str>,
    cx: &mut Context<EditorView>,
) -> Div {
    let sidebar_w = sidebar_width.clamp(180.0, 480.0);
    div()
        .w(px(sidebar_w))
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
        .rounded_none()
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
            hovered_sidebar_btn,
            cx,
        ))
}

/// Main workspace floating panel: tabs + breadcrumb + content.
///
/// `content` is the editor canvas (Code mode) or a rich preview
/// (Preview/Split mode for Markdown/Mermaid, or the image/PDF/binary view).
/// Every file type renders inside this same unified panel so the Tab Bar and
/// Breadcrumb are never hidden. The Status Bar is rendered separately at the
/// root level (see `view_render.rs`) so it spans continuously from `x = 44`
/// (right of the Activity Rail) to `x = window_width`, even when the Explorer
/// sidebar is open.
#[allow(clippy::too_many_arguments)]
pub fn main_panel(
    view: &EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    tabs: Div,
    content: Div,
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
        .rounded_none()
        .overflow_hidden()
        .child(tabs.flex_shrink_0())
        .child(breadcrumbs_bar::render_breadcrumbs_bar(view, cx, theme).flex_shrink_0())
        .child(content)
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
/// void). The home content is centered. The Status Bar is rendered separately
/// at the root level (see `view_render.rs`) so it spans continuously from
/// `x = 44` (right of the Activity Rail) to `x = window_width`.
pub fn home_panel(
    workspace: &Workspace,
    recent: &[std::path::PathBuf],
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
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
            div().flex().flex_col().flex_1().min_h_0().w_full().child(
                home_screen::render_home_screen(workspace, recent, theme, cx),
            ),
        )
}
