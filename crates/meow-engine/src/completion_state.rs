//! Pure IntelliSense state owned by `EditorSession`.
//!
//! Zero IO, zero threads, zero `gpui`/`meow-lsp`/`tokio` dependencies. Holds
//! the completion popup state, signature help state, and rename dialog state,
//! plus a pure `apply_text_edits` helper that applies a set of text edits as a
//! single atomic undo group. The UI layer (`meow-ui`) owns the `LspManager` and
//! drives this state from here.

use meow_core::Buffer;
/// A completion item in engine-native form (decoupled from `lsp_types`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EngineCompletionItem {
    pub label: String,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub insert_text: Option<String>,
    pub kind: crate::lsp_state::CompletionKind,
    pub is_snippet: bool,
}

/// A text edit in char-index form (UTF-16 LSP columns are converted to char
/// columns by the UI layer before calling [`apply_text_edits`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub start_char: usize,
    pub end_char: usize,
    pub new_text: String,
}

/// State of the floating completion popup.
#[derive(Debug, Clone, Default)]
pub struct CompletionPopupState {
    pub visible: bool,
    /// All items returned by LSP / local fallback (already ranked).
    pub items: Vec<EngineCompletionItem>,
    /// Indices into `items` matching the current prefix, in ranked order.
    pub filtered: Vec<usize>,
    pub selected: usize,
    pub scroll_offset: usize,
    pub anchor_line: usize,
    /// Character column where the current word started (popup replaces
    /// `start_col..cur_col` on accept).
    pub start_col: usize,
    pub prefix: String,
    pub from_lsp: bool,
}

impl CompletionPopupState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Open the popup at the given anchor with the provided (already ranked)
    /// items.
    pub fn open(
        &mut self,
        anchor_line: usize,
        start_col: usize,
        prefix: String,
        items: Vec<EngineCompletionItem>,
        from_lsp: bool,
    ) {
        self.items = items;
        self.from_lsp = from_lsp;
        self.anchor_line = anchor_line;
        self.start_col = start_col;
        self.selected = 0;
        self.scroll_offset = 0;
        self.visible = true;
        self.update_prefix(prefix);
    }

    /// Dismiss the popup.
    pub fn dismiss(&mut self) {
        self.visible = false;
        self.filtered.clear();
        self.selected = 0;
        self.scroll_offset = 0;
    }

    /// Is the popup currently open with at least one candidate?
    pub fn is_open(&self) -> bool {
        self.visible && !self.filtered.is_empty()
    }

    /// Re-rank/filter `filtered` against `prefix`. Auto-dismisses when the
    /// prefix no longer matches anything.
    pub fn update_prefix(&mut self, prefix: String) {
        let p = prefix.to_ascii_lowercase();
        self.prefix = prefix;
        self.filtered = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| {
                let l = it.label.to_ascii_lowercase();
                p.is_empty() || l.starts_with(&p) || fuzzy_contains(&l, &p)
            })
            .map(|(i, _)| i)
            .collect();
        if self.filtered.is_empty() {
            self.visible = false;
            self.selected = 0;
            self.scroll_offset = 0;
            return;
        }
        if self.selected >= self.filtered.len() {
            self.selected = self.filtered.len() - 1;
        }
        self.clamp_scroll();
        self.visible = true;
    }

    /// Select the next candidate (wrap-around), keeping `scroll_offset` within
    /// an 8-row window.
    pub fn select_next(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.filtered.len();
        self.clamp_scroll();
    }

    /// Select the previous candidate (wrap-around).
    pub fn select_prev(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        self.selected = (self.selected + self.filtered.len() - 1) % self.filtered.len();
        self.clamp_scroll();
    }

    fn clamp_scroll(&mut self) {
        let window = 8usize;
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset.saturating_add(window) {
            self.scroll_offset = self.selected.saturating_sub(window - 1);
        }
    }

    /// Accept the selected item: strip simple LSP snippet markers and return
    /// `(start_col, cleaned_insert_text)` so the UI can replace
    /// `start_col..cur_col` as one undoable edit.
    pub fn accept_selected(&self) -> Option<(usize, String)> {
        let idx = self.filtered.get(self.selected)?;
        let item = &self.items[*idx];
        let text = item.insert_text.as_deref().unwrap_or(&item.label);
        Some((self.start_col, strip_snippet_markers(text).to_string()))
    }
}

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

/// Pure LSP state aggregate owned by `EditorSession`.
#[derive(Debug, Clone, Default)]
pub struct CompletionState {
    pub completion: CompletionPopupState,
    pub signature: SignatureHelpState,
    pub rename: RenameDialogState,
}

/// Apply a set of text edits to `buffer` as a single atomic undo group.
///
/// Edits are applied in reverse document order (bottom-to-top,
/// right-to-left) by char index so earlier offsets never shift. `start_char`
/// and `end_char` are Rust `char` column indices on the edit's line.
pub fn apply_text_edits(buffer: &mut Buffer, edits: Vec<TextEdit>) {
    let mut edits = edits;
    edits.sort_by(|a, b| {
        b.start_char
            .cmp(&a.start_char)
            .then_with(|| b.end_char.cmp(&a.end_char))
    });
    buffer.begin_transaction();
    for edit in edits {
        buffer.replace_range(edit.start_char, edit.end_char, &edit.new_text);
    }
    buffer.commit_transaction();
}

/// Strip simple LSP snippet markers from insert text:
/// `$0` -> `""`, `$1`/`${1:...}` -> placeholder text.
fn strip_snippet_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '$' {
            match chars.peek() {
                Some('0') => {
                    chars.next();
                    continue; // drop final tabstop
                }
                Some('1') => {
                    chars.next();
                    // placeholder text until next '$' or end
                    while let Some(c) = chars.peek() {
                        if *c == '$' {
                            break;
                        }
                        out.push(*c);
                        chars.next();
                    }
                    continue;
                }
                Some('{') => {
                    chars.next(); // consume '{'
                    // read tabstop number
                    let mut num = String::new();
                    while let Some(c) = chars.peek() {
                        if c.is_ascii_digit() {
                            num.push(*c);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    if chars.peek() == Some(&':') {
                        chars.next(); // consume ':'
                        while let Some(c) = chars.peek() {
                            if *c == '}' {
                                break;
                            }
                            out.push(*c);
                            chars.next();
                        }
                        if chars.peek() == Some(&'}') {
                            chars.next(); // consume '}'
                        }
                    } else if chars.peek() == Some(&'}') {
                        chars.next(); // empty placeholder ${1}
                    }
                    continue;
                }
                _ => out.push(ch),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn fuzzy_contains(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let mut ni = 0;
    for ch in haystack.chars() {
        if ch == needle.chars().nth(ni).unwrap() {
            ni += 1;
            if ni == needle.len() {
                return true;
            }
        }
    }
    false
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

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::Position;

    fn item(label: &str) -> EngineCompletionItem {
        EngineCompletionItem {
            label: label.to_string(),
            detail: None,
            documentation: None,
            insert_text: None,
            kind: crate::lsp_state::CompletionKind::Variable,
            is_snippet: false,
        }
    }

    #[test]
    fn open_and_filter_prefix() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            0,
            "fo".to_string(),
            vec![item("foo"), item("bar"), item("foobar")],
            false,
        );
        assert!(st.completion.visible);
        let labels: Vec<String> = st
            .completion
            .filtered
            .iter()
            .map(|i| st.completion.items[*i].label.clone())
            .collect();
        assert!(labels.contains(&"foo".to_string()));
        assert!(labels.contains(&"foobar".to_string()));
        assert!(!labels.contains(&"bar".to_string()));
    }

    #[test]
    fn select_next_wraps_around() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            0,
            "".to_string(),
            vec![item("a"), item("b"), item("c")],
            false,
        );
        st.completion.select_next();
        assert_eq!(st.completion.selected, 1);
        st.completion.select_prev();
        assert_eq!(st.completion.selected, 0);
        st.completion.select_prev(); // wrap to last
        assert_eq!(st.completion.selected, 2);
    }

    #[test]
    fn accept_selected_strips_snippet_markers() {
        let mut st = CompletionState::default();
        st.completion.open(
            0,
            3,
            "fo".to_string(),
            vec![EngineCompletionItem {
                label: "foo".to_string(),
                insert_text: Some("foo(${1:arg})$0".to_string()),
                ..Default::default()
            }],
            false,
        );
        let (start_col, text) = st.completion.accept_selected().unwrap();
        assert_eq!(start_col, 3);
        assert_eq!(text, "foo(arg)");
    }

    #[test]
    fn apply_text_edits_reverse_order() {
        let mut buf = Buffer::empty();
        buf.insert_str(Position::origin(), "abcdef");
        apply_text_edits(
            &mut buf,
            vec![
                TextEdit {
                    start_char: 0,
                    end_char: 3,
                    new_text: "X".to_string(),
                },
                TextEdit {
                    start_char: 3,
                    end_char: 6,
                    new_text: "Y".to_string(),
                },
            ],
        );
        assert_eq!(buf.line_str(0).as_deref(), Some("XY"));
    }

    #[test]
    fn rename_open_and_dismiss() {
        let mut st = CompletionState::default();
        st.rename.open("foo_bar".to_string(), 2, 5);
        assert!(st.rename.visible);
        assert_eq!(st.rename.input, "foo_bar");
        assert_eq!(st.rename.cursor, 7);
        st.rename.dismiss();
        assert!(!st.rename.visible);
    }
}
