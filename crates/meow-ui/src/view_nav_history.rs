//! Cross-file jump list (`Ctrl-o` / `Ctrl-i`) and buffer marks (`m<a-z>` /
//! `'<a-z>`).
//!
//! Pure UI-layer navigation state layered on top of the engine's pure
//! [`meow_engine::jump_list::JumpList`].

use crate::view::EditorView;
use gpui::Context;
use meow_core::Position;
use meow_engine::jump_list::JumpLocation;
use std::path::Path;

/// Record a jump departure point before a significant jump (gd, Go-to-Symbol,
/// Live Grep open, Problems jump, :line jump). The UI calls this so `Ctrl-o`
/// can return here.
pub(crate) fn push_jump(view: &mut EditorView, path: &Path, pos: Position) {
    view.jump_list.push(JumpLocation {
        path: path.to_path_buf(),
        pos,
    });
}

/// Current buffer location as a `JumpLocation`, if a file is open.
fn current_location(view: &EditorView) -> Option<JumpLocation> {
    let buf = view.session.workspace.active_buffer()?;
    let path = buf.path.clone()?;
    Some(JumpLocation {
        path,
        pos: buf.cursor_position(),
    })
}

/// Jump back to the previous location: open/switch to `loc.path` and place the
/// cursor at `loc.pos`. Returns `true` if a jump target was found.
pub(crate) fn jump_back(view: &mut EditorView, cx: &mut Context<EditorView>) -> bool {
    let Some(current) = current_location(view) else {
        return false;
    };
    let Some(loc) = view.jump_list.jump_back(current) else {
        return false;
    };
    open_and_jump(view, cx, &loc.path, loc.pos)
}

/// Jump forward to the next location.
pub(crate) fn jump_forward(view: &mut EditorView, cx: &mut Context<EditorView>) -> bool {
    let Some(current) = current_location(view) else {
        return false;
    };
    let Some(loc) = view.jump_list.jump_forward() else {
        return false;
    };
    let _ = current;
    open_and_jump(view, cx, &loc.path, loc.pos)
}

/// Set a mark for the current buffer at the cursor position.
pub(crate) fn set_mark(view: &mut EditorView, ch: char) {
    let Some(buf) = view.session.workspace.active_buffer() else {
        return;
    };
    let path = match buf.path.clone() {
        Some(p) => p,
        None => return,
    };
    view.jump_marks.insert((path, ch), buf.cursor_position());
    view.session
        .workspace
        .set_status(format!("Mark '{ch}' set"));
}

/// Jump to a mark in the current file.
pub(crate) fn jump_to_mark(view: &mut EditorView, cx: &mut Context<EditorView>, ch: char) -> bool {
    let path = match view
        .session
        .workspace
        .active_buffer()
        .and_then(|b| b.path.clone())
    {
        Some(p) => p,
        None => return false,
    };
    let Some(pos) = view.jump_marks.get(&(path, ch)).copied() else {
        return false;
    };
    if let Some(buf) = view.session.workspace.active_buffer_mut() {
        buf.set_cursor_position(pos);
    }
    view.session
        .workspace
        .set_status(format!("Jumped to mark '{ch}'"));
    cx.notify();
    true
}

/// Handle a mark key in Normal mode: `m<char>` sets a path-keyed mark,
/// `'<char>` / `` `<char> `` jumps to it, and a bare `m` / `` ` `` / `'`
/// sets the pending state. Returns `true` when consumed.
pub(crate) fn handle_mark_key(
    view: &mut EditorView,
    key_str: &str,
    cx: &mut Context<EditorView>,
) -> bool {
    if let Some(pending) = view.mark_pending.take()
        && key_str.len() == 1
        && let Some(ch) = key_str.chars().next()
        && ch.is_ascii_lowercase()
    {
        if pending {
            set_mark(view, ch);
        } else {
            let _ = jump_to_mark(view, cx, ch);
        }
        cx.notify();
        return true;
    }
    // Bare `m` / `` ` `` / `'` sets the pending mark state; anything else
    // drops the pending state and falls through to vim.
    match key_str {
        "m" => {
            view.mark_pending = Some(true);
            cx.notify();
            true
        }
        "'" | "`" => {
            view.mark_pending = Some(false);
            cx.notify();
            true
        }
        _ => false,
    }
}

/// Open `path` (switching to an existing tab or opening a new one) and place
/// the cursor at `pos`. Returns `true` on success.
fn open_and_jump(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    path: &Path,
    pos: Position,
) -> bool {
    if !path.is_file() {
        return false;
    }
    let idx = view.session.workspace.open_file_replacing_scratch(path);
    view.session.workspace.switch_buffer(idx);
    if let Some(buf) = view.session.workspace.active_buffer_mut() {
        buf.set_cursor_position(pos);
    }
    view.reveal_active_file_if_explorer();
    view.sync_preview_state(cx);
    view.lsp_open_active_document();
    cx.notify();
    true
}
