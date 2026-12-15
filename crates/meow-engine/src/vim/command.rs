use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};
use std::path::PathBuf;

impl VimEngine {
    /// Command mode (`:`) key handling.
    pub(crate) fn command_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();

        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.command_buf.clear();
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                let cmd = self.command_buf.clone();
                self.command_buf.clear();
                cmds.extend(self.execute_command(cmd.trim()));
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Backspace => {
                self.command_buf.pop();
            }
            KeyInput::Char(c) => {
                self.command_buf.push(*c);
            }
            _ => {}
        }

        cmds
    }

    fn execute_command(&mut self, cmd: &str) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        let parts: Vec<&str> = cmd.splitn(2, ' ').collect();
        match parts.first().copied().unwrap_or("") {
            "w" => {
                cmds.push(EditorCommand::SaveBuffer);
                if parts.len() > 1 {
                    cmds.push(EditorCommand::SaveBufferAs(PathBuf::from(parts[1])));
                }
            }
            "q" => {
                cmds.push(EditorCommand::Quit { force: false });
            }
            "q!" => {
                cmds.push(EditorCommand::Quit { force: true });
            }
            "wq" | "x" => {
                cmds.push(EditorCommand::SaveBuffer);
                cmds.push(EditorCommand::Quit { force: false });
            }
            "e" => {
                if parts.len() > 1 {
                    cmds.push(EditorCommand::OpenFile(PathBuf::from(parts[1])));
                }
            }
            "bn" => cmds.push(EditorCommand::NextBuffer),
            "bp" => cmds.push(EditorCommand::PrevBuffer),
            "bd" => cmds.push(EditorCommand::CloseBuffer),
            "set" => {
                if parts.len() > 1 {
                    match parts[1] {
                        "rnu" | "nu" => {
                            cmds.push(EditorCommand::SetRelativeNumbers(true));
                        }
                        "nornu" | "nonu" => {
                            cmds.push(EditorCommand::SetRelativeNumbers(false));
                        }
                        "wrap" => {
                            cmds.push(EditorCommand::SetWrap(true));
                        }
                        "nowrap" => {
                            cmds.push(EditorCommand::SetWrap(false));
                        }
                        "invwrap" => {
                            cmds.push(EditorCommand::ToggleWrap);
                        }
                        "minimap" => {
                            cmds.push(EditorCommand::SetMinimap(true));
                        }
                        "nominimap" => {
                            cmds.push(EditorCommand::SetMinimap(false));
                        }
                        _ => {}
                    }
                }
            }
            c if c.starts_with('s') || c.starts_with("%s") => {
                if let Some(sub) = parse_substitute(c) {
                    cmds.push(sub);
                }
            }
            "noh" | "nohide" => {
                cmds.push(EditorCommand::ClearSearch);
            }
            _ => {
                if let Ok(line_num) = cmd.parse::<usize>() {
                    cmds.push(EditorCommand::MoveCursor(MoveDirection::DocumentStart, 1));
                    cmds.push(EditorCommand::MoveCursor(
                        MoveDirection::Down,
                        line_num.saturating_sub(1),
                    ));
                }
            }
        }
        cmds
    }
}

/// Parse a substitute command `:s/pat/rep/[flags]` or `:%s/pat/rep/[flags]`.
fn parse_substitute(cmd: &str) -> Option<EditorCommand> {
    let s = cmd.strip_prefix('%').unwrap_or(cmd);
    let s = s.strip_prefix('s').unwrap_or(s);
    let mut chars = s.chars();
    let delim = chars.next()?;
    let rest: String = chars.collect();
    let mut parts = rest.split(delim);
    let pattern = parts.next()?.to_string();
    let replacement = parts.next()?.to_string();
    let flags = parts.next().unwrap_or("");
    Some(EditorCommand::Substitute {
        pattern,
        replacement,
        global: flags.contains('g'),
        whole_buffer: cmd.starts_with('%'),
    })
}
