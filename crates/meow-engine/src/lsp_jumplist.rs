//! Path-aware jumplist (`gd` / `Ctrl+o` / `Ctrl+i`) and pending LSP actions.
//! Zero IO, zero threads, zero `gpui`/`meow-lsp` dependencies.

use std::path::PathBuf;

/// One entry in the LSP jumplist (path-aware, so `gd` works across files).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpEntry {
    pub path: PathBuf,
    pub line: usize,
    pub col: usize,
}

/// Pending LSP action set by the engine (e.g. on `gd` / `K` / `]d` / `[d`)
/// to be dispatched by the UI layer, which owns the `LspManager`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LspPendingAction {
    GoToDefinition,
    RequestHover,
    NextDiagnostic,
    PrevDiagnostic,
    /// Request code completion at the cursor (`Complete` command).
    CompleteRequest,
    /// Accept the selected completion candidate (`CompleteAccept` command).
    CompleteAccept,
    /// Request document formatting (`FormatDocument` command).
    FormatDocument,
    /// Rename the symbol under the cursor (`grn`).
    SymbolRename,
}

/// Path-aware jumplist with bounded history (max 100 entries).
///
/// `index` is the count of entries up to and including the current location
/// (1-based): the current location is `entries[index - 1]`.
#[derive(Debug, Clone, Default)]
pub struct LspJumplist {
    pub entries: Vec<JumpEntry>,
    pub index: usize,
}

const MAX_JUMPS: usize = 100;

impl LspJumplist {
    pub fn new() -> Self {
        Self::default()
    }

    /// Is there a previous location to jump back to?
    pub fn can_jump_back(&self) -> bool {
        self.index > 1
    }

    /// Is there a next location to jump forward to?
    pub fn can_jump_forward(&self) -> bool {
        self.index < self.entries.len()
    }

    /// Push a jump entry, deduplicating against the current position and
    /// truncating the forward stack.
    pub fn push(&mut self, entry: JumpEntry) {
        // Avoid duplicating the current position.
        if self.index > 0 && self.entries[self.index - 1] == entry {
            return;
        }
        // Truncate forward history when a new jump is added.
        self.entries.truncate(self.index);
        self.entries.push(entry);
        if self.entries.len() > MAX_JUMPS {
            self.entries.remove(0);
            self.index = self.index.saturating_sub(1);
        } else {
            self.index = self.entries.len();
        }
    }

    /// Jump back to the previous location.
    pub fn jump_back(&mut self) -> Option<JumpEntry> {
        if self.index <= 1 {
            return None;
        }
        self.index -= 1;
        Some(self.entries[self.index - 1].clone())
    }

    /// Jump forward to the next location.
    pub fn jump_forward(&mut self) -> Option<JumpEntry> {
        if self.index >= self.entries.len() {
            return None;
        }
        let entry = self.entries[self.index].clone();
        self.index += 1;
        Some(entry)
    }
}
