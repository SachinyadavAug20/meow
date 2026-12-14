use super::VimEngine;
use meow_core::{EditorCommand, KeyInput};

impl VimEngine {
    /// Handle register-related prefix (`"a`, `"0`, `"_`, `"+`, `"*`).
    #[allow(dead_code)]
    pub(crate) fn register_prefix(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let _ = key;
        None
    }

    /// Handle mark operations: `m<a-z>` set, `'<a-z>` jump to line, `` `<a-z> `` jump to pos.
    #[allow(dead_code)]
    pub(crate) fn mark_op(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let _ = key;
        None
    }

    /// Macro recording/playback: `q<a-z>` record, `@<a-z>` play, `@@` repeat last.
    #[allow(dead_code)]
    pub(crate) fn macro_op(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let _ = key;
        None
    }

    /// Buffer a key while recording a macro, or stop recording on `q`.
    pub(crate) fn macro_record(&mut self, key: &KeyInput) -> Vec<EditorCommand> {
        if matches!(key, KeyInput::Char('q')) {
            let reg = self.recording_macro.take().unwrap_or('a');
            let recorded = std::mem::take(&mut self.macro_buffer);
            self.macros.insert(reg, recorded);
            self.last_macro = Some(reg);
            Vec::new()
        } else {
            self.macro_buffer.push(key.clone());
            Vec::new()
        }
    }

    /// Replay a previously recorded macro by re-running its keys through
    /// `process_key` (with a recursion depth guard).
    pub(crate) fn macro_replay(&mut self, reg: char) -> Vec<EditorCommand> {
        if self.macro_depth >= 50 {
            return Vec::new();
        }
        self.macro_depth += 1;
        let keys = self.macros.get(&reg).cloned().unwrap_or_default();
        let mut cmds: Vec<EditorCommand> = Vec::new();
        for key in keys {
            cmds.extend(self.process_key(key.clone()));
        }
        self.macro_depth = self.macro_depth.saturating_sub(1);
        cmds
    }

    /// Store `text` into the named register `reg_name`, or the unnamed register
    /// when `reg_name` is `None`. Clears the pending register selection.
    pub(crate) fn store_register(&mut self, reg_name: Option<char>, text: String, linewise: bool) {
        if let Some(r) = reg_name {
            let reg = self.registers.named.entry(r).or_default();
            reg.text = text;
            reg.linewise = linewise;
        } else {
            self.register.text = text;
            self.register.linewise = linewise;
        }
    }

    /// Paste from the named register `pending_register`, or the unnamed register.
    /// If `external_paste_text` is set (OS clipboard content that differs from
    /// meow's internal register), use that instead and consume it.
    pub(crate) fn paste_register(&mut self) -> (String, bool) {
        if let Some(text) = self.external_paste_text.take() {
            return (text, false);
        }
        let reg_name = self.pending_register.take();
        if let Some(r) = reg_name {
            let reg = self.registers.named.entry(r).or_default();
            (reg.text.clone(), reg.linewise)
        } else {
            (self.register.text.clone(), self.register.linewise)
        }
    }
}
