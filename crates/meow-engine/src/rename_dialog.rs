//! State of the inline rename dialog (`grn`).
//!
//! Pure state (zero `gpui`/`meow-lsp`/`tokio` dependencies).

/// State of the inline rename dialog (`grn`).
#[derive(Debug, Clone, Default)]
pub struct RenameDialogState {
    pub visible: bool,
    pub old_name: String,
    pub input: String,
    pub cursor: usize,
    pub line: usize,
    pub col: usize,
    pub error: Option<String>,
}

impl RenameDialogState {
    pub fn open(&mut self, old_name: String, line: usize, col: usize) {
        self.visible = true;
        let len = old_name.chars().count();
        self.old_name = old_name.clone();
        self.input = old_name;
        self.cursor = len;
        self.line = line;
        self.col = col;
        self.error = None;
    }

    pub fn dismiss(&mut self) {
        self.visible = false;
        self.error = None;
    }
}

/// Extract the identifier word under `char_col` within `line_text`, used to
/// pre-fill the rename dialog (`grn`). Returns `None` when the cursor is not
/// on an identifier character.
pub fn word_at(line_text: &str, char_col: usize) -> Option<String> {
    let len = line_text.chars().count();
    if char_col >= len {
        return None;
    }
    let ch = line_text.chars().nth(char_col).unwrap();
    if !(ch.is_alphanumeric() || ch == '_') {
        return None;
    }
    let mut start = char_col;
    while start > 0 {
        let c = line_text.chars().nth(start - 1).unwrap();
        if c.is_alphanumeric() || c == '_' {
            start -= 1;
        } else {
            break;
        }
    }
    let mut end = char_col + 1;
    while end < len {
        let c = line_text.chars().nth(end).unwrap();
        if c.is_alphanumeric() || c == '_' {
            end += 1;
        } else {
            break;
        }
    }
    if start == end {
        None
    } else {
        Some(line_text.chars().skip(start).take(end - start).collect())
    }
}
