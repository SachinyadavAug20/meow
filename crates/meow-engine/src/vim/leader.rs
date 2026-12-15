use meow_core::{EditorCommand, KeyInput, Mode};

use super::{PendingKey, VimEngine};

impl VimEngine {
    /// Leader key shortcuts (`<Space> X`).
    pub(crate) fn leader_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        match key {
            KeyInput::Char('e') => {
                cmds.push(EditorCommand::SetMode(Mode::FileExplorer));
            }
            KeyInput::Char('f') => {
                self.pending = PendingKey::LeaderF;
            }
            KeyInput::Char('g') => {
                cmds.push(EditorCommand::SetMode(Mode::LiveGrep));
            }
            KeyInput::Char('t') => {
                self.pending = PendingKey::LeaderT;
            }
            KeyInput::Char('w') => {
                cmds.push(EditorCommand::SaveBuffer);
            }
            KeyInput::Char('q') => {
                cmds.push(EditorCommand::Quit { force: false });
            }
            KeyInput::Char('b') => {
                self.pending = PendingKey::LeaderB; // wait for n/p/d
            }
            _ => {}
        }
        cmds
    }

    /// Second character of a `<Space>b` sequence: `n` = next buffer, `p` =
    /// previous buffer, `d` = close buffer. Any other key cancels the sequence.
    pub(crate) fn leader_b_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        self.pending = PendingKey::None;
        match key {
            KeyInput::Char('n') => {
                cmds.push(EditorCommand::NextBuffer);
            }
            KeyInput::Char('p') => {
                cmds.push(EditorCommand::PrevBuffer);
            }
            KeyInput::Char('d') => {
                cmds.push(EditorCommand::CloseBuffer);
            }
            _ => {}
        }
        cmds
    }

    /// Second character of a `<Space>f` sequence: `f` = fuzzy finder, `g` = live
    /// project grep. Any other key cancels the pending sequence.
    pub(crate) fn leader_f_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        self.pending = PendingKey::None;
        match key {
            KeyInput::Char('f') => {
                cmds.push(EditorCommand::SetMode(Mode::FilePicker));
            }
            KeyInput::Char('g') => {
                cmds.push(EditorCommand::SetMode(Mode::LiveGrep));
            }
            _ => {}
        }
        cmds
    }

    /// Second character of a `<Space>t` sequence: `h` opens the Theme Picker.
    /// Any other key cancels the sequence.
    pub(crate) fn leader_t_key(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        let mut cmds: Vec<EditorCommand> = Vec::new();
        self.pending = PendingKey::None;
        if let KeyInput::Char('h') = key {
            // Empty theme id opens the live-preview Theme Picker modal.
            cmds.push(EditorCommand::SetTheme(String::new()));
        }
        cmds
    }
}
