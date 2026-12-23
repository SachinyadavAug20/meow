use super::VimEngine;
use meow_core::{EditorCommand, KeyInput, Mode};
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
        let ex_cmds = [
            "e",
            "edit",
            "w",
            "wq",
            "q",
            "q!",
            "r",
            "set",
            "help",
            "noh",
            "bn",
            "bp",
            "bd",
            "wa",
            "wqa",
            "reloadconfig",
        ];
        for c in ex_cmds {
            if c.starts_with(buf) {
                matches.push(c.to_string());
            }
        }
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
}
