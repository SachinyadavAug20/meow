use crate::vim::VimEngine;
use crate::workspace::Workspace;
use meow_core::{EditorCommand, Position, Selection};
use std::path::Path;

pub(crate) fn apply_cmd_ext(
    workspace: &mut Workspace,
    _vim: &mut VimEngine,
    _selection: &mut Selection,
    cmd: EditorCommand,
) -> Option<Position> {
    match cmd {
        EditorCommand::ReadFile(path) => {
            let full_path = if path.is_relative() {
                workspace
                    .root_dir
                    .as_deref()
                    .unwrap_or(Path::new(""))
                    .join(path)
            } else {
                path
            };
            match std::fs::read_to_string(&full_path) {
                Ok(mut text) => {
                    if !text.is_empty() && !text.ends_with('\n') {
                        text.push('\n');
                    }
                    if let Some(buf) = workspace.active_buffer_mut() {
                        let pos = buf.cursor_position();
                        let insert_pos = Position {
                            line: pos.line.saturating_add(1),
                            col: 0,
                        };
                        buf.begin_insert_session();
                        buf.insert_str(insert_pos, &text);
                        buf.end_insert_session();
                        buf.set_cursor_position(Position {
                            line: pos.line.saturating_add(1),
                            col: 0,
                        });
                        workspace.set_status(format!("Read {} lines", text.lines().count()));
                    }
                }
                Err(e) => workspace.set_status(format!("Cannot read {}: {e}", full_path.display())),
            }
            None
        }
        EditorCommand::ReadShell(cmd) => {
            let root = workspace
                .root_dir
                .as_deref()
                .unwrap_or(Path::new(""))
                .to_path_buf();
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(&cmd)
                .current_dir(&root)
                .output();
            if let Ok(out) = output {
                let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                if let Some(buf) = workspace.active_buffer_mut() {
                    let pos = buf.cursor_position();
                    let insert_pos = Position {
                        line: pos.line.saturating_add(1),
                        col: 0,
                    };
                    buf.begin_insert_session();
                    buf.insert_str(insert_pos, &text);
                    buf.end_insert_session();
                    buf.set_cursor_position(Position {
                        line: pos.line.saturating_add(1),
                        col: 0,
                    });
                    workspace.set_status(format!("Read {} lines", text.lines().count()));
                }
            } else {
                workspace.set_status("Shell failed".to_string());
            }
            None
        }
        EditorCommand::Shell(cmd) => {
            let root = workspace
                .root_dir
                .as_deref()
                .unwrap_or(Path::new(""))
                .to_path_buf();
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(&cmd)
                .current_dir(&root)
                .output();
            match output {
                Ok(out) => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    let msg = if !stderr.is_empty() {
                        format!("{stdout}{stderr}")
                    } else {
                        stdout.to_string()
                    };
                    let display = if msg.lines().count() <= 1 {
                        msg.trim().to_string()
                    } else {
                        format!("{} lines", msg.lines().count())
                    };
                    workspace.set_status(display);
                }
                Err(e) => workspace.set_status(format!("Shell failed: {e}")),
            }
            None
        }
        EditorCommand::SetOption(name, enabled) => {
            let (canonical, is_toggle) = if name.starts_with("inv_") {
                (name.strip_prefix("inv_").unwrap_or(&name).to_string(), true)
            } else {
                (name.clone(), false)
            };
            let actual = match canonical.as_str() {
                "ignorecase" => {
                    if is_toggle {
                        workspace.ignorecase = !workspace.ignorecase;
                        workspace.ignorecase
                    } else {
                        workspace.ignorecase = enabled;
                        workspace.ignorecase
                    }
                }
                "hlsearch" => {
                    if is_toggle {
                        workspace.hlsearch = !workspace.hlsearch;
                        workspace.hlsearch
                    } else {
                        workspace.hlsearch = enabled;
                        workspace.hlsearch
                    }
                }
                "incsearch" => {
                    if is_toggle {
                        workspace.incsearch = !workspace.incsearch;
                        workspace.incsearch
                    } else {
                        workspace.incsearch = enabled;
                        workspace.incsearch
                    }
                }
                "number" => {
                    if is_toggle {
                        workspace.number = !workspace.number;
                        workspace.number
                    } else {
                        workspace.number = enabled;
                        workspace.number
                    }
                }
                "wrap" => {
                    if is_toggle {
                        workspace.wrap = !workspace.wrap;
                        workspace.wrap
                    } else {
                        workspace.wrap = enabled;
                        workspace.wrap
                    }
                }
                "minimap" => {
                    if is_toggle {
                        workspace.minimap = !workspace.minimap;
                        workspace.minimap
                    } else {
                        workspace.minimap = enabled;
                        workspace.minimap
                    }
                }
                "relativenumber" => {
                    if is_toggle {
                        workspace.show_relative_numbers = !workspace.show_relative_numbers;
                        workspace.show_relative_numbers
                    } else {
                        workspace.show_relative_numbers = enabled;
                        workspace.show_relative_numbers
                    }
                }
                "autopairs" => {
                    if is_toggle {
                        workspace.autopairs = !workspace.autopairs;
                        workspace.autopairs
                    } else {
                        workspace.autopairs = enabled;
                        workspace.autopairs
                    }
                }
                _ => {
                    workspace.set_status(format!("Unknown option: {canonical}"));
                    enabled
                }
            };
            workspace.set_status(format!("{} {}", canonical, if actual { "" } else { "no" }));
            None
        }
        _ => None,
    }
}
