//! `execute_command` for `:ex` commands — extracted from `vim/command.rs`
//! to keep that file under the 300 LOC cap.

use meow_core::{EditorCommand, MoveDirection};
use std::path::PathBuf;

impl super::VimEngine {
    /// Execute an `:ex` command string, returning the `EditorCommand`s it
    /// produces. Called from [`VimEngine::command_mode`] on Enter.
    pub(crate) fn execute_command(
        &mut self,
        cmd: &str,
        visual_range: Option<(usize, usize)>,
    ) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        let cmd = cmd.strip_prefix(':').unwrap_or(cmd);
        if let Some(rest) = cmd.strip_prefix("'<,'>") {
            let rest = rest.trim();
            if !rest.is_empty() {
                let rest_parts: Vec<&str> = rest.splitn(2, ' ').collect();
                match rest_parts.first().copied().unwrap_or("") {
                    rest_cmd if rest_cmd == "w" || rest_cmd.starts_with("w ") => {
                        if rest_parts.len() > 1
                            && let (Some(sl), Some(el)) =
                                (visual_range.map(|(s, _)| s), visual_range.map(|(_, e)| e))
                        {
                            cmds.push(EditorCommand::WriteRange {
                                start_line: sl,
                                end_line: el,
                                path: PathBuf::from(rest_parts[1]),
                            });
                        }
                    }
                    rest_cmd if rest_cmd == "s" || rest_cmd.starts_with("s/") => {
                        if let Some(sub) = parse_substitute(rest_cmd, visual_range) {
                            cmds.push(sub);
                        }
                    }
                    "d" => {
                        if let (Some(sl), Some(el)) =
                            (visual_range.map(|(s, _)| s), visual_range.map(|(_, e)| e))
                        {
                            cmds.push(EditorCommand::DeleteRange {
                                start_line: sl,
                                end_line: el,
                            });
                        }
                    }
                    "y" => {
                        if let (Some(sl), Some(el)) =
                            (visual_range.map(|(s, _)| s), visual_range.map(|(_, e)| e))
                        {
                            cmds.push(EditorCommand::YankRange {
                                start_line: sl,
                                end_line: el,
                            });
                        }
                    }
                    _ => {}
                }
            }
            return cmds;
        }
        // Handle `:!<cmd>` — shell execution. The '!' is attached to the
        // command, so check for it before splitn breaks it apart.
        if let Some(rest) = cmd.strip_prefix('!') {
            let rest = rest.trim();
            if !rest.is_empty() {
                cmds.push(EditorCommand::Shell(rest.to_string()));
            }
            return cmds;
        }
        let parts: Vec<&str> = cmd.splitn(2, ' ').collect();
        match parts.first().copied().unwrap_or("") {
            "w" => {
                cmds.push(EditorCommand::SaveBuffer);
                if parts.len() > 1 {
                    cmds.push(EditorCommand::WriteToPath(PathBuf::from(parts[1])));
                }
            }
            "saveas" => {
                if parts.len() > 1 {
                    cmds.push(EditorCommand::WriteToPath(PathBuf::from(parts[1])));
                }
            }
            "q" => {
                cmds.push(EditorCommand::Quit { force: false });
            }
            "q!" => {
                cmds.push(EditorCommand::Quit { force: true });
            }
            "qa" => {
                cmds.push(EditorCommand::QuitAll { force: false });
            }
            "qa!" => {
                cmds.push(EditorCommand::QuitAll { force: true });
            }
            "wq" | "x" => {
                cmds.push(EditorCommand::SaveBuffer);
                cmds.push(EditorCommand::Quit { force: false });
            }
            "wqa" | "xa" => {
                cmds.push(EditorCommand::QuitAllSave);
            }
            "e" => {
                // `:e` with no path reloads the active file from disk.
                cmds.push(EditorCommand::ReloadFile { force: false });
            }
            "e!" => {
                // `:e!` force-reloads the active file from disk.
                cmds.push(EditorCommand::ReloadFile { force: true });
            }
            "bd" | "bdelete" | "tabclose" | "tabc" => {
                cmds.push(EditorCommand::CloseBuffer);
            }
            "bd!" | "bdelete!" => {
                cmds.push(EditorCommand::CloseTabForce);
            }
            "tabonly" | "only" => {
                cmds.push(EditorCommand::CloseOtherTabs);
            }
            "wa" => {
                cmds.push(EditorCommand::QuitAllSave);
            }
            "bn" => cmds.push(EditorCommand::NextBuffer),
            "bp" => cmds.push(EditorCommand::PrevBuffer),
            "set" => {
                if parts.len() > 1 {
                    for flag in parts[1].split_whitespace() {
                        if let Some(cmd) = super::setopt::parse_set_option(flag) {
                            cmds.push(cmd);
                        }
                    }
                }
            }
            c if c.starts_with('s') || c.starts_with("%s") => {
                if let Some(sub) = parse_substitute(c, visual_range) {
                    cmds.push(sub);
                }
            }
            "noh" | "nohide" => {
                cmds.push(EditorCommand::ClearSearch);
            }
            "r" => {
                if let Some(rest) = parts.get(1) {
                    let rest = rest.trim();
                    if let Some(cmd_str) = rest.strip_prefix('!') {
                        cmds.push(EditorCommand::ReadShell(cmd_str.to_string()));
                    } else if !rest.is_empty() {
                        cmds.push(EditorCommand::ReadFile(PathBuf::from(rest)));
                    }
                }
            }
            "help" => {
                cmds.push(EditorCommand::Help);
            }
            "theme" => {
                cmds.push(EditorCommand::SetTheme(
                    parts.get(1).map(|s| s.to_string()).unwrap_or_default(),
                ));
            }
            "config" => {
                let target = parts.get(1).copied().unwrap_or("");
                cmds.push(match target {
                    "reload" => EditorCommand::ConfigReload,
                    "local" => EditorCommand::ConfigOpenLocal,
                    _ => EditorCommand::ConfigOpenGlobal,
                });
            }
            "reloadconfig" => {
                cmds.push(EditorCommand::ConfigReload);
            }
            _ => {
                if let Ok(line_num) = cmd.parse::<usize>() {
                    cmds.push(EditorCommand::MoveCursor(MoveDirection::DocumentStart, 1));
                    cmds.push(EditorCommand::MoveCursor(
                        MoveDirection::Down,
                        line_num.saturating_sub(1),
                    ));
                } else if !cmd.trim().is_empty() {
                    cmds.push(EditorCommand::StatusMessage(format!(
                        "Not an editor command: {cmd}"
                    )));
                }
            }
        }
        cmds
    }
}

/// Parse a `:s/pat/repl/` substitute command.
fn parse_substitute(cmd: &str, visual_range: Option<(usize, usize)>) -> Option<EditorCommand> {
    let mut chars = cmd
        .strip_prefix('%')
        .unwrap_or(cmd)
        .strip_prefix('s')?
        .chars();
    let delim = chars.next()?;
    let rest: String = chars.collect();
    let mut parts = rest.split(delim);
    let (range_start, range_end) = visual_range.unwrap_or((0, 0));
    Some(EditorCommand::Substitute {
        pattern: parts.next()?.to_string(),
        replacement: parts.next()?.to_string(),
        global: parts.next().unwrap_or("").contains('g'),
        whole_buffer: cmd.starts_with('%'),
        range_start,
        range_end,
        confirm: parts.next().unwrap_or("").contains('c'),
    })
}
