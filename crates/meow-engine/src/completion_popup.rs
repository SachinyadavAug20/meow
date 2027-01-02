//! State of the floating completion popup.
//!
//! Pure state (zero `gpui`/`meow-lsp`/`tokio` dependencies). The UI layer owns
//! the `LspManager` and drives this state from `meow-ui`.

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
/// columns by the UI layer before calling
/// [`crate::completion_state::apply_text_edits`]).
///
/// `start_line`/`start_char` and `end_line`/`end_char` are Rust `char` column
/// indices on their respective lines; `apply_text_edits` converts them to
/// absolute rope indices before applying.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub start_line: usize,
    pub start_char: usize,
    pub end_line: usize,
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
    /// Whether the user has explicitly navigated the list (↑/↓/C-n/C-p).
    /// `Enter` only accepts when this is `true`; `Tab` always accepts.
    pub explicitly_selected: bool,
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
        self.explicitly_selected = false;
        self.update_prefix(prefix);
    }

    /// Dismiss the popup.
    pub fn dismiss(&mut self) {
        self.visible = false;
        self.filtered.clear();
        self.selected = 0;
        self.scroll_offset = 0;
        self.explicitly_selected = false;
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
        self.explicitly_selected = false;
        self.filtered = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| {
                let l = clean_label(&it.label).to_ascii_lowercase();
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
        self.explicitly_selected = true;
        self.clamp_scroll();
    }

    /// Select the previous candidate (wrap-around).
    pub fn select_prev(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        self.selected = (self.selected + self.filtered.len() - 1) % self.filtered.len();
        self.explicitly_selected = true;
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
        let text = clean_label(text);
        Some((self.start_col, strip_snippet_markers(text).to_string()))
    }
}

/// Strip leading `•` bullet and whitespace from LSP completion labels (e.g.
/// `•EDESTADDRREQ` → `EDESTADDRREQ`) so they don't break filtering or insertion.
fn clean_label(label: &str) -> &str {
    label.trim_start_matches('•').trim_start()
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

/// Fuzzy-match `needle` against `haystack`: characters of `needle` must appear
/// in order in `haystack` (not necessarily contiguous).
fn fuzzy_contains(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let mut needle_chars = needle.chars();
    let mut current = needle_chars.next();
    for ch in haystack.chars() {
        if Some(ch) == current {
            current = needle_chars.next();
            if current.is_none() {
                return true;
            }
        }
    }
    false
}
