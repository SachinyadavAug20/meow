use crate::vim::{RegisterKind, VimEngine};
use crate::workspace::Workspace;
use crate::workspace_search::find_next_match;
use meow_core::{EditorCommand, Mode, Position, Selection};

pub(crate) fn apply_cmd_ext2(
    workspace: &mut Workspace,
    vim: &mut VimEngine,
    selection: &mut Selection,
    cmd: EditorCommand,
) -> Option<Position> {
    match cmd {
        EditorCommand::Help => {
            workspace.home_screen = false;
            if let Some(idx) = workspace.buffers.iter().position(|b| b.title() == "Help") {
                workspace.active_buffer = idx;
            } else {
                let mut buf = meow_core::Buffer::empty();
                buf.display_title = Some("Help".to_string());
                buf.insert_str(meow_core::Position::origin(), include_str!("../help.txt"));
                buf.dirty = false;
                workspace.buffers.push(buf);
                workspace.active_buffer = workspace.buffers.len() - 1;
            }
            vim.mode = Mode::Normal;
            *selection = Selection::caret(Position::origin());
            None
        }
        EditorCommand::WriteRange {
            start_line,
            end_line,
            path,
        } => {
            let buf_count = workspace
                .active_buffer()
                .map(|b| b.line_count())
                .unwrap_or(0);
            let end = end_line.min(buf_count.saturating_sub(1));
            if start_line <= end
                && let Some(buf) = workspace.active_buffer()
            {
                let mut text = String::new();
                for i in start_line..=end {
                    if i > start_line {
                        text.push('\n');
                    }
                    text.push_str(&buf.line_str(i).unwrap_or_default());
                }
                match std::fs::write(&path, &text) {
                    Ok(()) => workspace.set_status(format!("Wrote {} lines", end - start_line + 1)),
                    Err(e) => workspace.set_status(format!("Write failed: {e}")),
                }
            }
            None
        }
        EditorCommand::DeleteRange {
            start_line,
            end_line,
        } => {
            let buf_count = workspace
                .active_buffer()
                .map(|b| b.line_count())
                .unwrap_or(0);
            let end = end_line.min(buf_count.saturating_sub(1));
            if start_line > end {
                return None;
            }
            let buf = workspace.active_buffer_mut()?;
            let mut yank_text = String::new();
            for i in start_line..=end {
                if i > start_line {
                    yank_text.push('\n');
                }
                yank_text.push_str(&buf.line_str(i).unwrap_or_default());
            }
            vim.register.text = yank_text;
            vim.register.kind = RegisterKind::Linewise;
            let start_char = buf.pos_to_char(Position {
                line: start_line,
                col: 0,
            });
            let end_line_actual = end.min(buf.line_count().saturating_sub(1));
            let end_pos = if end_line_actual + 1 < buf.line_count() {
                Position {
                    line: end_line_actual + 1,
                    col: 0,
                }
            } else {
                Position {
                    line: end_line_actual,
                    col: buf.line_len(end_line_actual).unwrap_or(0),
                }
            };
            let end_char = buf.pos_to_char_inclusive(end_pos);
            buf.delete_range(start_char, end_char);
            let new_line = start_line.min(buf.line_count().saturating_sub(1));
            buf.set_cursor_position(Position {
                line: new_line,
                col: 0,
            });
            vim.mode = Mode::Normal;
            None
        }
        EditorCommand::YankRange {
            start_line,
            end_line,
        } => {
            let buf_count = workspace
                .active_buffer()
                .map(|b| b.line_count())
                .unwrap_or(0);
            let end = end_line.min(buf_count.saturating_sub(1));
            if start_line > end {
                return None;
            }
            let buf = workspace.active_buffer()?;
            let mut text = String::new();
            for i in start_line..=end {
                if i > start_line {
                    text.push('\n');
                }
                text.push_str(&buf.line_str(i).unwrap_or_default());
            }
            vim.register.text = text;
            vim.register.kind = RegisterKind::Linewise;
            vim.mode = Mode::Normal;
            None
        }
        EditorCommand::FindNext { forward } => {
            let buf = workspace.active_buffer_mut()?;
            let pattern = if matches!(vim.mode, Mode::Search { .. }) {
                vim.search_buf.as_str()
            } else {
                vim.last_search
                    .as_ref()
                    .map(|(p, _)| p.as_str())
                    .unwrap_or("")
            };
            if pattern.is_empty() {
                return None;
            }
            let pos = buf.cursor_position();
            let case_override = if matches!(vim.mode, Mode::Search { .. }) {
                vim.search_force_ic
            } else {
                None
            };
            let new_pos = find_next_match(buf, pattern, pos, forward, case_override)?;
            buf.set_cursor_position(new_pos);
            let sel = if matches!(vim.mode, Mode::Visual | Mode::VisualLine) {
                Selection::new(selection.anchor, new_pos)
            } else {
                Selection::caret(new_pos)
            };
            *selection = sel;
            Some(new_pos)
        }
        _ => None,
    }
}
