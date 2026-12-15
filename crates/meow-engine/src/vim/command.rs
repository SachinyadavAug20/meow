use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};
use std::path::PathBuf;
impl VimEngine {
    pub(crate) fn command_mode(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.command_buf.clear();
                self.visual_range = None;
                self.completion_matches.clear();
                self.completion_idx = 0;
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Enter => {
                let cmd = self.command_buf.clone();
                self.command_buf.clear();
                self.completion_matches.clear();
                self.completion_idx = 0;
                let range = self.visual_range.take();
                cmds.extend(self.execute_command(cmd.trim(), range));
                cmds.push(EditorCommand::SetMode(Mode::Normal));
            }
            KeyInput::Backspace => {
                self.command_buf.pop();
                self.completion_matches.clear();
                self.completion_idx = 0;
            }
            KeyInput::Tab => self.complete_command(true),
            KeyInput::Char(c) => {
                self.command_buf.push(*c);
                self.completion_matches.clear();
                self.completion_idx = 0;
            }
            KeyInput::Ctrl('n') => self.complete_command(true),
            KeyInput::Ctrl('p') => self.complete_command(false),
            KeyInput::Ctrl('d') => {
                cmds.extend(self.show_completions());
            }
            KeyInput::F(1) => cmds.push(EditorCommand::Help),
            KeyInput::Up => self.complete_command(false),
            KeyInput::Down => self.complete_command(true),
            _ => {}
        }
        cmds
    }
    fn complete_command(&mut self, forward: bool) {
        if self.completion_matches.is_empty() {
            self.completion_matches = self.compute_completions();
            if self.completion_matches.is_empty() {
                return;
            }
        }
        if forward {
            self.completion_idx = (self.completion_idx + 1) % self.completion_matches.len();
        } else {
            self.completion_idx =
                self.completion_idx.saturating_sub(1) % self.completion_matches.len();
        }
        if let Some(m) = self.completion_matches.get(self.completion_idx) {
            self.command_buf = m.clone();
        }
    }
    fn compute_completions(&self) -> Vec<String> {
        let buf = &self.command_buf;
        let mut matches: Vec<String> = Vec::new();
        // Ex-command completions.
        let ex_cmds = [
            "e", "edit", "w", "wq", "q", "q!", "r", "set", "help", "noh", "bn", "bp", "bd", "wa",
            "wqa",
        ];
        for c in ex_cmds {
            if c.starts_with(buf) {
                matches.push(c.to_string());
            }
        }
        // File path completions after `:e `: `:edit `: `:r `: `:w `.
        let Some(path_prefix) = buf
            .strip_prefix("e ")
            .or_else(|| buf.strip_prefix("edit "))
            .or_else(|| buf.strip_prefix("r "))
            .or_else(|| buf.strip_prefix("w "))
        else {
            return matches;
        };
        if let Ok(entries) = std::fs::read_dir(path_prefix) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    matches.push(format!("{}{}", path_prefix, name));
                }
            }
        }
        matches.sort();
        matches.dedup();
        matches
    }
    fn show_completions(&mut self) -> Vec<EditorCommand> {
        if self.completion_matches.is_empty() {
            self.completion_matches = self.compute_completions();
            if self.completion_matches.is_empty() {
                return vec![EditorCommand::StatusMessage("No matches".to_string())];
            }
        }
        let display: String = self.completion_matches.clone().join("  ");
        vec![EditorCommand::StatusMessage(format!(
            "Completions: {display}"
        ))]
    }
    fn execute_command(
        &mut self,
        cmd: &str,
        visual_range: Option<(usize, usize)>,
    ) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        // Strip a leading ':' if present (command buffers start with ':').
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
        // Handle :!<cmd> — shell execution. The '!' is attached to the command,
        // so check for it before splitn breaks it apart.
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
                    for flag in parts[1].split_whitespace() {
                        if let Some((name, enabled)) = parse_set_option(flag) {
                            let is_toggle = flag.starts_with("inv");
                            cmds.push(EditorCommand::SetOption(
                                if is_toggle {
                                    format!("inv_{name}")
                                } else {
                                    name
                                },
                                enabled,
                            ));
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
fn parse_set_option(flag: &str) -> Option<(String, bool)> {
    let flag = flag.trim();
    if flag.is_empty() {
        return None;
    }
    let (name, enabled) = flag.strip_prefix("no").map_or((flag, true), |n| (n, false));
    let canonical = match name.strip_prefix("inv").unwrap_or(name) {
        "ic" | "ignorecase" => "ignorecase",
        "is" | "incsearch" => "incsearch",
        "hls" | "hlsearch" => "hlsearch",
        "nu" | "number" => "number",
        "rnu" | "relativenumber" => "relativenumber",
        "wrap" => "wrap",
        "minimap" => "minimap",
        _ => return None,
    };
    Some((canonical.to_string(), enabled))
}
