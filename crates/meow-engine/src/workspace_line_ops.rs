use crate::vim::{RegisterKind, VimEngine};
use crate::workspace::Workspace;
use meow_core::Position;

/// `o`: open a new empty line below the current line, without ever splitting
/// the current line even when the cursor is mid-line.
pub(crate) fn apply_open_line_below(workspace: &mut Workspace) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = pos.line;
    let line_len = buf.line_str(line).unwrap_or_default().chars().count();

    // Insert a newline at the inclusive end of the current line, which appends
    // a fresh empty line below without splitting the current line's content.
    buf.insert_str(
        Position {
            line,
            col: line_len,
        },
        "\n",
    );
    buf.set_cursor_position(Position {
        line: line + 1,
        col: 0,
    });
    Some(buf.cursor_position())
}

/// `O`: open a new empty line above the current line.
pub(crate) fn apply_open_line_above(workspace: &mut Workspace) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = pos.line;

    // Insert a newline at the start of the current line, which inserts a fresh
    // empty line above and shifts the current line down.
    buf.insert_str(Position { line, col: 0 }, "\n");
    buf.set_cursor_position(Position { line, col: 0 });
    Some(buf.cursor_position())
}

/// `J` / `gJ`: join the current line with the next line.
pub(crate) fn apply_join_lines(workspace: &mut Workspace, add_space: bool) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = pos.line;
    let line_count = buf.line_count();
    if line + 1 >= line_count {
        return Some(buf.cursor_position());
    }

    let cur = buf.line_str(line).unwrap_or_default();
    let nxt = buf.line_str(line + 1).unwrap_or_default();

    if cur.is_empty() {
        // Current line empty: just remove the newline that ends it, merging
        // with the next line. Cursor stays put.
        let char_idx = buf.pos_to_char_inclusive(Position { line, col: 0 });
        buf.delete_range(char_idx, char_idx + 1);
        return Some(buf.cursor_position());
    }

    let cur_ends_ws = cur.chars().last().is_some_and(|c| c.is_whitespace());
    let nxt_starts_ws = nxt.chars().next().is_some_and(|c| c.is_whitespace());
    let nxt_trimmed: String = nxt.chars().skip_while(|c| c.is_whitespace()).collect();
    let insert_space = add_space && !cur_ends_ws && !nxt_starts_ws && !nxt_trimmed.is_empty();

    let mut joined = cur.to_string();
    if insert_space {
        joined.push(' ');
    }
    joined.push_str(&nxt_trimmed);

    // Replace everything from the start of the current line through the
    // newline that terminates the next line.
    let start_char = buf.pos_to_char(Position { line, col: 0 });
    let end_char = buf.pos_to_char_inclusive(Position {
        line: line + 1,
        col: nxt.chars().count(),
    });
    buf.replace_range(start_char, end_char, &joined);

    // Cursor lands on the joining space (or end of the first line).
    let new_col = cur.chars().count();
    buf.set_cursor_position(Position { line, col: new_col });
    Some(buf.cursor_position())
}

/// `r<c>`: replace the character under the cursor in place; cursor stays.
pub(crate) fn apply_replace_char(workspace: &mut Workspace, ch: char) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line_len = buf.line_len(pos.line).unwrap_or(0);
    if pos.col >= line_len {
        return Some(buf.cursor_position());
    }
    let char_idx = buf.pos_to_char(pos);
    buf.replace_range(char_idx, char_idx + 1, &ch.to_string());
    // `replace_range` advances the cursor past the replacement; move it back so
    // it stays on the replaced character, exactly like Neovim.
    buf.set_cursor_position(pos);
    Some(buf.cursor_position())
}

/// `S` / `cc`: clear the current line's content, yank it linewise, and enter
/// Insert mode at column 0 (Neovim default without autoindent). The line
/// itself is never deleted.
pub(crate) fn apply_change_line(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
) -> Option<Position> {
    let buf = workspace.active_buffer_mut()?;
    let pos = buf.cursor_position();
    let line = pos.line;
    let line_str = buf.line_str(line).unwrap_or_default();
    let line_len_chars = line_str.chars().count();

    vim.store_register(None, line_str.clone(), RegisterKind::Linewise);

    if line_len_chars > 0 {
        let start = buf.pos_to_char(Position { line, col: 0 });
        let end = buf.pos_to_char_inclusive(Position {
            line,
            col: line_len_chars,
        });
        buf.delete_range(start, end);
    }
    buf.set_cursor_position(Position { line, col: 0 });
    Some(buf.cursor_position())
}
