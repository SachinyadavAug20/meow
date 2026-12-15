use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, ShapedLine, Styled,
    Window, div, px,
};
use meow_core::{Buffer, Mode, Position};
use meow_engine::explorer::FileExplorer;
use meow_engine::workspace::Workspace;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::{
    activity_rail, breadcrumb, canvas, canvas_row::CanvasRow, home_screen, minimap, sidebar,
    status_bar, theme::Theme, view::EditorView,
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
    cx: &mut Context<EditorView>,
) -> Div {
    div()
        .w(px(sidebar::SIDEBAR_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .min_h_0()
        .child(sidebar::render_sidebar(
            workspace, explorer, git_status, theme, cx,
        ))
}

/// Main workspace floating panel: tabs + breadcrumb + canvas + status bar.
#[allow(clippy::too_many_arguments)]
pub fn main_panel(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    tabs: Div,
    visible_lines: Vec<CanvasRow>,
    scroll_left: usize,
    cursor_pos: meow_core::Position,
    selection: meow_core::Selection,
    vim_mode: Mode,
    cursor_visible: bool,
    line_count: usize,
    cell_h: f32,
    screen_rows: usize,
    shaped_lines: Vec<ShapedLine>,
    filename: &str,
    dirty: bool,
    search_info: &str,
    line: usize,
    col: usize,
    language: meow_core::Language,
    font_size: f32,
    status_msg: &str,
    mode_label: &str,
    mode_color: u32,
    search_pattern: Option<&str>,
    window: &mut Window,
    line_sigs: &[(f32, Option<u32>)],
    theme_name: &str,
) -> Div {
    div()
        .flex()
        .flex_1()
        .flex_col()
        .min_w(px(0.0))
        .h_full()
        .overflow_hidden()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded(gpui::px(10.0))
        .overflow_hidden()
        .child(tabs.flex_shrink_0())
        .child(breadcrumb::render_breadcrumb(workspace, theme, cx).flex_shrink_0())
        .child({
            let window_width = window.bounds().size.width.to_f64() as f32;
            let show_minimap = window_width > 960.0 && workspace.minimap;
            let mut editor_area = div()
                .id("editor-canvas")
                .flex()
                .flex_row()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(canvas::render_canvas(canvas::CanvasProps {
                    visible_lines,
                    shaped_lines,
                    cursor_pos,
                    selection,
                    scroll_top: workspace.scroll_top,
                    vim_mode,
                    cursor_visible,
                    line_count,
                    scroll_left,
                    show_relative: workspace.show_relative_numbers,
                    theme: theme.clone(),
                    search_pattern: search_pattern.map(|s| s.to_string()),
                    font: gpui::font(theme.code_font.clone()),
                }));
            editor_area.interactivity().on_mouse_down(
                MouseButton::Left,
                cx.listener(EditorView::handle_mouse_down),
            );
            if show_minimap {
                let minimap = minimap::render_minimap(
                    line_count,
                    workspace.scroll_top,
                    screen_rows,
                    cell_h,
                    line_sigs,
                    theme,
                    cx,
                );
                editor_area = editor_area.child(minimap);
            }
            editor_area
        })
        .child(status_bar::render_status_bar(
            mode_label,
            mode_color,
            workspace.git_branch.as_deref(),
            workspace.wrap,
            filename,
            dirty,
            status_msg,
            search_info,
            line,
            col,
            line_count,
            language,
            font_size,
            theme,
            cx,
            false,
            theme_name,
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
pub fn home_panel(
    workspace: &Workspace,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    theme_name: &str,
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
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full()
                .items_center()
                .justify_center()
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
                status_msg_empty(),
                "",
                0,
                0,
                0,
                meow_core::Language::PlainText,
                14.0,
                theme,
                cx,
                true,
                theme_name,
            )
            .flex_shrink_0(),
        )
}

fn status_msg_empty() -> &'static str {
    ""
}
