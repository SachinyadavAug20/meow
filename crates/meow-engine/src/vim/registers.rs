use meow_core::{EditorCommand, KeyInput, Position};

use crate::vim::VimEngine;

use std::collections::HashMap;

/// Register kind: how pasted text behaves relative to line boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RegisterKind {
    /// Text is inserted at the cursor column (charwise `p`/`P`).
    #[default]
    Charwise,
    /// Text is inserted as whole lines above/below the current line.
    Linewise,
    /// Text is inserted as a block (visual-block `p`/`P`).
    Blockwise,
}

/// A single register entry: the text plus its kind.
#[derive(Debug, Clone, Default)]
pub struct Register {
    pub text: String,
    pub kind: RegisterKind,
}

/// The yank register (`"0`) plus named registers (`"a`-`"z`).
#[derive(Debug, Clone, Default)]
pub struct Registers {
    pub yank: Register,
    pub named: HashMap<char, Register>,
}

#[allow(dead_code)]
impl VimEngine {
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
    ///
    /// `"A`-`"Z` append to named register `a`-`z`.
    pub(crate) fn store_register(
        &mut self,
        reg_name: Option<char>,
        text: String,
        kind: RegisterKind,
    ) {
        if let Some(r) = reg_name {
            let reg_key = if r.is_ascii_uppercase() {
                r.to_ascii_lowercase()
            } else {
                r
            };
            let reg = self.registers.named.entry(reg_key).or_default();
            if r.is_ascii_uppercase() && !reg.text.is_empty() {
                reg.text.push('\n');
                reg.text.push_str(&text);
            } else {
                reg.text = text;
            }
            reg.kind = kind;
        } else {
            self.register.text = text;
            self.register.kind = kind;
        }
    }

    /// Store text into the yank register `"0` (yank operations only).
    /// Deletes and changes must NOT touch this register — so `yy` then `dd`
    /// then `"0p` pastes the yanked text exactly as in Neovim.
    pub(crate) fn store_yank(&mut self, text: String, kind: RegisterKind) {
        self.registers.yank.text = text;
        self.registers.yank.kind = kind;
        // The unnamed register also reflects the yank.
        self.register.text = self.registers.yank.text.clone();
        self.register.kind = kind;
    }

    /// Shift the delete-history ring `"1`..`"9` on a linewise delete.
    pub(crate) fn shift_delete_ring(&mut self, text: String) {
        self.registers.named.remove(&'9');
        for i in (1..9).rev() {
            let from = char::from_digit(i as u32, 10).unwrap_or('1');
            let to = char::from_digit((i + 1) as u32, 10).unwrap_or('2');
            if let Some(reg) = self.registers.named.get(&from).cloned() {
                self.registers.named.insert(to, reg);
            } else {
                self.registers.named.remove(&to);
            }
        }
        self.registers.named.insert(
            '1',
            Register {
                text,
                kind: RegisterKind::Linewise,
            },
        );
    }

    /// Paste from the named register `pending_register`, the yank register `"0`,
    /// or the unnamed register. Returns `(text, kind)`.
    ///
    /// The black-hole register `"_` yields empty text.
    pub(crate) fn paste_register(&mut self) -> (String, RegisterKind) {
        if let Some(text) = self.external_paste_text.take() {
            return (text, RegisterKind::Charwise);
        }
        let reg_name = self.pending_register.take();
        match reg_name {
            Some('_') => (String::new(), RegisterKind::Charwise),
            Some('0') => {
                let reg = self.registers.named.get(&'0').cloned().unwrap_or_default();
                (reg.text, reg.kind)
            }
            Some(r) if r.is_ascii_alphabetic() => {
                let key = r.to_ascii_lowercase();
                let reg = self.registers.named.get(&key).cloned().unwrap_or_default();
                (reg.text, reg.kind)
            }
            Some(r) if r.is_ascii_digit() && r != '0' => {
                let reg = self.registers.named.get(&r).cloned().unwrap_or_default();
                (reg.text, reg.kind)
            }
            Some('"') | None => (self.register.text.clone(), self.register.kind),
            Some(_) => (String::new(), RegisterKind::Charwise),
        }
    }

    /// Yank text into `"0` and (if linewise) the delete ring.
    pub(crate) fn register_yank(&mut self, text: String, linewise: bool) {
        let kind = if linewise {
            RegisterKind::Linewise
        } else {
            RegisterKind::Charwise
        };
        self.store_yank(text.clone(), kind);
        if linewise {
            self.shift_delete_ring(text);
        }
    }

    /// Delete text into the unnamed register (and `"1`-`"9` ring if linewise).
    /// Does NOT touch the yank register `"0`.
    pub(crate) fn register_delete(&mut self, text: String, linewise: bool) {
        let kind = if linewise {
            RegisterKind::Linewise
        } else {
            RegisterKind::Charwise
        };
        self.register.text = text.clone();
        self.register.kind = kind;
        if linewise {
            self.shift_delete_ring(text);
        }
    }

    /// Change text into the unnamed register. Does NOT touch `"0`.
    pub(crate) fn register_change(&mut self, text: String, linewise: bool) {
        let kind = if linewise {
            RegisterKind::Linewise
        } else {
            RegisterKind::Charwise
        };
        self.register.text = text.clone();
        self.register.kind = kind;
        if linewise {
            self.shift_delete_ring(text);
        }
    }

    /// Put register text at the current cursor position.
    /// `after = true` pastes after cursor (charwise) / below line (linewise).
    /// `after = false` pastes before cursor (charwise) / above line (linewise).
    pub(crate) fn register_put(
        &mut self,
        buf: &mut meow_core::Buffer,
        after: bool,
    ) -> Option<Vec<EditorCommand>> {
        let (text, kind) = self.paste_register();
        if text.is_empty() {
            return Some(Vec::new());
        }
        let pos = buf.cursor_position();
        let line_len = buf.line_len(pos.line).unwrap_or(0);

        match kind {
            RegisterKind::Linewise => {
                let lines: Vec<&str> = text.lines().collect();
                if lines.is_empty() {
                    return Some(Vec::new());
                }
                let target_line = if after { pos.line + 1 } else { pos.line };
                let mut new_text = String::new();
                for (i, line) in lines.iter().enumerate() {
                    if i > 0 {
                        new_text.push('\n');
                    }
                    new_text.push_str(line);
                }
                new_text.push('\n');

                let insert_pos = Position {
                    line: target_line,
                    col: 0,
                };
                buf.insert_str(insert_pos, &new_text);

                let first_non_blank = lines[0]
                    .chars()
                    .position(|c| !c.is_whitespace())
                    .unwrap_or(0);
                Some(vec![EditorCommand::MoveCursorTo(Position {
                    line: target_line,
                    col: first_non_blank,
                })])
            }
            RegisterKind::Charwise => {
                let char_idx = buf.pos_to_char_inclusive(pos);
                let _ = char_idx;
                buf.insert_str(
                    Position {
                        line: pos.line,
                        col: pos.col,
                    },
                    &text,
                );

                let target_col = if after {
                    (pos.col + text.chars().count())
                        .saturating_sub(1)
                        .min(line_len)
                } else {
                    pos.col
                };
                Some(vec![EditorCommand::MoveCursorTo(Position {
                    line: pos.line,
                    col: target_col,
                })])
            }
            RegisterKind::Blockwise => {
                buf.insert_str(pos, &text);
                Some(vec![])
            }
        }
    }
}
