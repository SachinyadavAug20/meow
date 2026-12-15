use crate::workspace::{FileEntry, Workspace};
use meow_core::{Buffer, Position};
use std::path::PathBuf;

/// Smart-case: case-sensitive if the pattern contains an uppercase letter.
pub fn smart_case(pattern: &str) -> bool {
    pattern.chars().any(|c| c.is_uppercase())
}

/// Convert a character column to a byte offset within `s`.
fn char_to_byte(s: &str, col: usize) -> usize {
    s.char_indices().nth(col).map(|(b, _)| b).unwrap_or(s.len())
}

/// Convert a byte offset to a character column within `s`.
fn byte_to_char(s: &str, byte: usize) -> usize {
    s[..byte.min(s.len())].chars().count()
}

/// Find the first occurrence of `pattern` at or after `from_col` on the line.
pub fn find_from(
    line_str: &str,
    pattern: &str,
    from_col: usize,
    case_sensitive: bool,
) -> Option<usize> {
    // An empty pattern would match at every byte offset and loop forever when
    // callers re-search from the match end (which is unchanged for `pat_len == 0`).
    if pattern.is_empty() {
        return None;
    }
    let start_byte = char_to_byte(line_str, from_col);
    if case_sensitive {
        line_str[start_byte..]
            .find(pattern)
            .map(|byte| byte_to_char(line_str, start_byte + byte))
    } else {
        let haystack = line_str[start_byte..].to_lowercase();
        let needle = pattern.to_lowercase();
        haystack
            .find(&needle)
            .map(|byte| byte_to_char(line_str, start_byte + byte))
    }
}

#[allow(dead_code)]
/// Find the last occurrence of `pattern` ending at or before `from_col`.
fn find_before(
    line_str: &str,
    pattern: &str,
    from_col: usize,
    case_sensitive: bool,
) -> Option<usize> {
    let end_byte = char_to_byte(line_str, from_col);
    let haystack = &line_str[..end_byte];
    let mut last = None;
    let mut start = 0;
    if case_sensitive {
        while let Some(byte) = haystack[start..].find(pattern) {
            let abs = start + byte;
            last = Some(byte_to_char(line_str, abs));
            // Advance past the matched bytes (pattern.len() is the byte length).
            start = abs + pattern.len();
        }
    } else {
        let lowered = haystack.to_lowercase();
        let needle = pattern.to_lowercase();
        while let Some(byte) = lowered[start..].find(&needle) {
            let abs = start + byte;
            last = Some(byte_to_char(line_str, abs));
            start = abs + pattern.len();
        }
    }
    last
}

#[allow(dead_code)]
/// Find the next/previous match of `pattern` starting from `start`.
pub(crate) fn find_next_match(
    buf: &Buffer,
    pattern: &str,
    mut start: Position,
    forward: bool,
    case_override: Option<bool>,
) -> Option<Position> {
    if pattern.is_empty() {
        return None;
    }
    let line_count = buf.line_count();
    if line_count == 0 {
        return None;
    }
    let case_sensitive = case_override.unwrap_or_else(|| smart_case(pattern));
    loop {
        let line_str = buf.line_str(start.line).unwrap_or_default();
        let found = if forward {
            find_from(&line_str, pattern, start.col, case_sensitive)
        } else {
            find_before(&line_str, pattern, start.col, case_sensitive)
        };
        if let Some(col) = found {
            return Some(Position {
                line: start.line,
                col,
            });
        }
        if forward {
            if start.line + 1 < line_count {
                start.line += 1;
                start.col = 0;
            } else {
                return None;
            }
        } else {
            if start.line == 0 {
                return None;
            }
            start.line -= 1;
            start.col = buf.line_len(start.line).unwrap_or(0);
        }
    }
}

#[allow(dead_code)]
/// The word under the cursor (alphanumeric + underscore), or `None`.
pub(crate) fn word_under_cursor(buf: &Buffer, pos: Position) -> Option<String> {
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    if pos.col >= chars.len() {
        return None;
    }
    let c = chars[pos.col];
    if !c.is_alphanumeric() && c != '_' {
        return None;
    }
    let mut start = pos.col;
    while start > 0
        && (chars[start.saturating_sub(1)].is_alphanumeric()
            || chars[start.saturating_sub(1)] == '_')
    {
        start -= 1;
    }
    let mut end = pos.col;
    while end < chars.len() && (chars[end].is_alphanumeric() || chars[end] == '_') {
        end += 1;
    }
    Some(chars[start..end].iter().collect())
}

/// Fuzzy-find the first file (case-insensitive substring on the file name)
/// under the file tree, searching directories first.
pub(crate) fn find_fuzzy_file(workspace: &Workspace, query: &str) -> Option<PathBuf> {
    let q = query.to_lowercase();
    for entry in &workspace.file_tree {
        if let Some(p) = find_fuzzy_file_entry(entry, &q) {
            return Some(p);
        }
    }
    None
}

fn find_fuzzy_file_entry(entry: &FileEntry, q: &str) -> Option<PathBuf> {
    let name = entry.name.to_lowercase();
    if (q.is_empty() || name.contains(q)) && !entry.is_dir {
        return Some(entry.path.clone());
    }
    for child in &entry.children {
        if let Some(p) = find_fuzzy_file_entry(child, q) {
            return Some(p);
        }
    }
    None
}
