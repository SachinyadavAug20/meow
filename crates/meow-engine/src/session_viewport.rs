//! Viewport scroll execution for `EditorSession`.
//!
//! Implements exact Neovim math for every `ViewportScroll` variant, tracking
//! `viewport_top`, `viewport_rows`, and `scrolloff` on `Workspace`, with
//! scrolloff auto-follow during normal cursor movement.

use crate::session::EditorSession;
use crate::vim::VimEngine;
use crate::workspace::Workspace;
use meow_core::{EditorCommand, Position, ViewportScroll};

/// Buffer line count accessor.
fn line_count(workspace: &Workspace) -> usize {
    workspace
        .active_buffer()
        .map(|b| b.line_count())
        .unwrap_or(1)
        .max(1)
}

/// Cursor line (0-based).
fn cursor_line(workspace: &Workspace) -> usize {
    workspace
        .active_buffer()
        .map(|b| b.cursor_position().line)
        .unwrap_or(0)
}

/// Set cursor to (line, first_non_blank_col) on the given line.
fn goto_first_non_blank(workspace: &mut Workspace, line: usize) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let line_len = buf.line_len(line).unwrap_or(0);
    let col = if line_len == 0 {
        0
    } else {
        // First non-blank character.
        let line_str = buf.line_str(line).unwrap_or_default();
        line_str
            .chars()
            .position(|c| !c.is_whitespace())
            .unwrap_or(line_len.saturating_sub(1))
    };
    buf.set_cursor_position(Position { line, col });
    Some(Position { line, col })
}

/// Move cursor to (line, first_non_blank) if different from current.
fn move_cursor_to_first_non_blank(
    workspace: &mut Workspace,
    target_line: usize,
) -> Option<Position> {
    let current = workspace.active_buffer()?.cursor_position();
    if current.line == target_line {
        // Already on the target line; still move to first non-blank.
        return goto_first_non_blank(workspace, target_line);
    }
    goto_first_non_blank(workspace, target_line)
}

/// Apply a `ViewportScroll` command to the workspace. Returns the new cursor
/// position if the cursor was moved, otherwise None.
///
/// Sets `workspace.viewport_scroll_dirty = true` whenever `viewport_top` is
/// explicitly updated, so the UI layer knows to apply it without auto-follow.
pub(crate) fn apply_viewport_scroll(
    workspace: &mut Workspace,
    _vim: &mut VimEngine,
    scroll: ViewportScroll,
) -> Option<Position> {
    let total = line_count(workspace);
    let rows = workspace.viewport_rows.max(1);
    let eff_so = workspace.scrolloff.min(rows.saturating_sub(1) / 2);
    let max_top = total.saturating_sub(1); // allow scrolling past EOF like Neovim
    let cur_line = cursor_line(workspace);
    let mut new_pos: Option<Position> = None;

    match scroll {
        ViewportScroll::CenterCursor => {
            // zz: viewport_top = cursor.line.saturating_sub(rows / 2).min(max_top)
            let new_top = cur_line.saturating_sub(rows / 2).min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
        }
        ViewportScroll::CenterCursorFirstNonBlank => {
            let new_top = cur_line.saturating_sub(rows / 2).min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, cur_line);
        }
        ViewportScroll::TopCursor => {
            // zt: viewport_top = cursor.line.saturating_sub(eff_so).min(max_top)
            let new_top = cur_line.saturating_sub(eff_so).min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
        }
        ViewportScroll::TopCursorFirstNonBlank => {
            let new_top = cur_line.saturating_sub(eff_so).min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, cur_line);
        }
        ViewportScroll::BottomCursor => {
            // zb: viewport_top = cursor.line.saturating_sub(rows - 1 - eff_so).min(max_top)
            let new_top = cur_line
                .saturating_sub(rows.saturating_sub(1).saturating_sub(eff_so))
                .min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
        }
        ViewportScroll::BottomCursorFirstNonBlank => {
            let new_top = cur_line
                .saturating_sub(rows.saturating_sub(1).saturating_sub(eff_so))
                .min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, cur_line);
        }
        ViewportScroll::ScrollLinesDown(n) => {
            // Ctrl-e: viewport_top = (viewport_top + n).min(max_top)
            // If cursor.line < viewport_top + eff_so, clamp cursor up.
            let new_top = workspace.viewport_top.saturating_add(n).min(max_top);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            let bottom_edge = new_top.saturating_add(eff_so);
            if cur_line < bottom_edge {
                let target = bottom_edge.min(total.saturating_sub(1));
                new_pos = move_cursor_to_first_non_blank(workspace, target);
            }
        }
        ViewportScroll::ScrollLinesUp(n) => {
            // Ctrl-y: viewport_top = viewport_top.saturating_sub(n)
            // If cursor.line > viewport_top + rows - 1 - eff_so, clamp cursor down.
            let new_top = workspace.viewport_top.saturating_sub(n);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            let top_edge = new_top.saturating_add(rows.saturating_sub(1).saturating_sub(eff_so));
            if cur_line > top_edge {
                let target = top_edge.min(total.saturating_sub(1));
                new_pos = move_cursor_to_first_non_blank(workspace, target);
            }
        }
        ViewportScroll::HalfPageDown(count) => {
            // Ctrl-d: step = count.unwrap_or(rows / 2).max(1); move both viewport_top
            // and cursor.line by step.
            let step = count.unwrap_or((rows / 2).max(1));
            let new_top = workspace.viewport_top.saturating_add(step).min(max_top);
            let new_line = cur_line.saturating_add(step).min(total.saturating_sub(1));
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, new_line);
        }
        ViewportScroll::HalfPageUp(count) => {
            // Ctrl-u: step = count.unwrap_or(rows / 2).max(1); move both up.
            let step = count.unwrap_or((rows / 2).max(1));
            let new_top = workspace.viewport_top.saturating_sub(step);
            let new_line = cur_line.saturating_sub(step);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, new_line);
        }
        ViewportScroll::PageDown(count) => {
            // Ctrl-f: step = rows.saturating_sub(2).max(1) * count
            let step = rows.saturating_sub(2).max(1) * count;
            let new_top = workspace.viewport_top.saturating_add(step).min(max_top);
            let new_line = cur_line.saturating_add(step).min(total.saturating_sub(1));
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, new_line);
        }
        ViewportScroll::PageUp(count) => {
            // Ctrl-b: step = rows.saturating_sub(2).max(1) * count
            let step = rows.saturating_sub(2).max(1) * count;
            let new_top = workspace.viewport_top.saturating_sub(step);
            let new_line = cur_line.saturating_sub(step);
            workspace.viewport_top = new_top;
            workspace.viewport_scroll_dirty = true;
            new_pos = move_cursor_to_first_non_blank(workspace, new_line);
        }
        ViewportScroll::CursorToScreenTop(n) => {
            // H: target = (viewport_top + eff_so + n - 1).min(viewport_top + rows - 1).min(total - 1)
            let visible_end =
                (workspace.viewport_top + rows.saturating_sub(1)).min(total.saturating_sub(1));
            let target = (workspace
                .viewport_top
                .saturating_add(eff_so)
                .saturating_add(n.saturating_sub(1)))
            .min(visible_end);
            new_pos = move_cursor_to_first_non_blank(workspace, target);
        }
        ViewportScroll::CursorToScreenMiddle => {
            // M: target = viewport_top + (visible_end - viewport_top) / 2
            let visible_end =
                (workspace.viewport_top + rows.saturating_sub(1)).min(total.saturating_sub(1));
            let target =
                workspace.viewport_top + (visible_end.saturating_sub(workspace.viewport_top)) / 2;
            new_pos = move_cursor_to_first_non_blank(workspace, target);
        }
        ViewportScroll::CursorToScreenBottom(n) => {
            // L: target = visible_end.saturating_sub(eff_so).saturating_sub(n - 1).max(viewport_top)
            let visible_end =
                (workspace.viewport_top + rows.saturating_sub(1)).min(total.saturating_sub(1));
            let target = visible_end
                .saturating_sub(eff_so)
                .saturating_sub(n.saturating_sub(1))
                .max(workspace.viewport_top);
            new_pos = move_cursor_to_first_non_blank(workspace, target);
        }
    }

    new_pos
}

/// Scrolloff auto-follow during normal cursor movement.
///
/// Ensures the cursor stays at least `eff_so` lines away from the top/bottom
/// edge of the viewport (unless at the top/bottom of the file). Does NOT
/// overwrite an explicit `viewport_scroll_dirty` scroll (zz/zt/zb/Ctrl-e/...).
pub(crate) fn ensure_cursor_visible_with_scrolloff(
    workspace: &mut Workspace,
    _vim: &mut VimEngine,
) -> Option<Position> {
    if workspace.viewport_scroll_dirty {
        // An explicit viewport scroll was just applied; don't fight it.
        return None;
    }

    let total = line_count(workspace);
    let rows = workspace.viewport_rows.max(1);
    let eff_so = workspace.scrolloff.min(rows.saturating_sub(1) / 2);
    let cur_line = cursor_line(workspace);
    let cur_top = workspace.scroll_top;
    let max_top = total.saturating_sub(rows);

    let mut new_top = cur_top;

    // If cursor is above the top scrolloff margin, scroll up.
    if cur_line < new_top.saturating_add(eff_so) {
        new_top = cur_line.saturating_sub(eff_so);
    }
    // If cursor is below the bottom scrolloff margin, scroll down.
    let bottom_limit = new_top.saturating_add(rows.saturating_sub(1).saturating_sub(eff_so));
    if cur_line > bottom_limit {
        new_top = cur_line.saturating_sub(rows.saturating_sub(1).saturating_sub(eff_so));
    }

    new_top = new_top.min(max_top);

    if new_top != cur_top {
        workspace.scroll_top = new_top;
        workspace.viewport_top = new_top;
    }

    None
}

impl EditorSession {
    /// Handle a `ViewportScroll` editor command. Returns `Some(pos)` if the
    /// command moved the cursor, `None` if it only scrolled the viewport.
    /// Returns `None` for non-ViewportScroll commands.
    pub(crate) fn apply_viewport_command(&mut self, cmd: &EditorCommand) -> Option<Position> {
        match cmd {
            EditorCommand::ViewportScroll(scroll) => {
                apply_viewport_scroll(&mut self.workspace, &mut self.vim, *scroll)
            }
            _ => None,
        }
    }
}
