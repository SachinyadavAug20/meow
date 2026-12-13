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
            "q" | "q!" => {
                cmds.push(EditorCommand::Quit);
            }
            "wq" | "x" => {
                cmds.push(EditorCommand::SaveBuffer);
                cmds.push(EditorCommand::Quit);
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
                        _ => {}
                    }
                }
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
