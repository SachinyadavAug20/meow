//! State of the floating signature help bar.
//!
//! Pure state (zero `gpui`/`meow-lsp`/`tokio` dependencies).

/// State of the floating signature help bar.
#[derive(Debug, Clone, Default)]
pub struct SignatureHelpState {
    pub visible: bool,
    pub label: String,
    pub active_param: Option<u32>,
    pub docs: Option<String>,
    pub anchor_line: usize,
    pub anchor_col: usize,
}

impl SignatureHelpState {
    pub fn show(&mut self, label: String, active_param: Option<u32>, docs: Option<String>) {
        self.visible = true;
        self.label = label;
        self.active_param = active_param;
        self.docs = docs;
    }

    pub fn dismiss(&mut self) {
        self.visible = false;
    }
}
