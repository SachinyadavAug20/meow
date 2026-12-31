use crate::explorer::{ExplorerAction, ExplorerPrompt, FileExplorer};
use crate::workspace::Workspace;
use meow_core::{EditorCommand, KeyInput, Mode};
use std::path::Path;

/// Drive one key press while the explorer is focused.
///
/// Returns editor commands to execute. `None` means the key was not handled by
/// the explorer (fall back to normal mode).
pub(crate) fn handle_explorer_key(
    ws: &mut Workspace,
    explorer: &mut FileExplorer,
    key: &KeyInput,
) -> Option<Vec<EditorCommand>> {
    // An active prompt consumes input until confirmed or cancelled.
    if explorer.prompt.is_some() {
        return handle_explorer_prompt(ws, explorer, key);
    }

    match key {
        KeyInput::Esc | KeyInput::Ctrl('[') | KeyInput::Ctrl('f') | KeyInput::Char('q') => {
            return Some(vec![EditorCommand::SetMode(Mode::Normal)]);
        }
        KeyInput::Char('j') | KeyInput::Down => {
            explorer.move_selected(1);
        }
        KeyInput::Char('k') | KeyInput::Up => {
            explorer.move_selected(-1);
        }
        KeyInput::Enter | KeyInput::Char('l') | KeyInput::Char('o') => {
            if let Some(item) = explorer.selected_item() {
                if item.is_dir {
                    explorer.toggle_dir();
                } else {
                    return Some(vec![
                        EditorCommand::OpenFile(item.path.clone()),
                        EditorCommand::SetMode(Mode::Normal),
                    ]);
                }
            }
        }
        KeyInput::Char('h') => {
            explorer.go_parent();
        }
        KeyInput::Char('a') => {
            explorer.start_prompt(ExplorerAction::Create);
        }
        KeyInput::Char('r') => {
            explorer.start_prompt(ExplorerAction::Rename);
        }
        KeyInput::Char('d') => {
            if explorer.selected_item().is_some() {
                explorer.prompt = Some(ExplorerPrompt {
                    action: ExplorerAction::Delete,
                    buf: String::new(),
                });
            }
        }
        KeyInput::Char('R') => {
            explorer.refresh();
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// Handle input while an explorer prompt is active.
fn handle_explorer_prompt(
    ws: &mut Workspace,
    explorer: &mut FileExplorer,
    key: &KeyInput,
) -> Option<Vec<EditorCommand>> {
    match key {
        KeyInput::Esc | KeyInput::Ctrl('[') => {
            explorer.prompt = None;
        }
        KeyInput::Enter => {
            return explorer.prompt_confirm(ws).map(|cmd| vec![cmd]);
        }
        KeyInput::Backspace => {
            explorer.prompt_backspace();
        }
        KeyInput::Char(c) => {
            explorer.prompt_char(*c);
        }
        _ => {}
    }
    Some(Vec::new())
}

/// Delete the file or directory at `path` (recursively for directories).
///
/// Returns a `Result` so the UI can surface I/O errors via toast instead of
/// panicking on a failed delete.
pub fn delete_explorer_entry(path: &Path, is_dir: bool) -> Result<(), String> {
    if is_dir {
        std::fs::remove_dir_all(path).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }
}
