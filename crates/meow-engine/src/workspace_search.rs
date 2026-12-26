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
    meow_core::utf8::byte_idx_to_char_col(s, byte)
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
    let start_col = byte_to_char(line_str, start_byte);
    if case_sensitive {
        line_str[start_byte..]
            .find(pattern)
            .map(|byte| start_col + byte_to_char(&line_str[start_byte..], byte))
    } else {
        let haystack = line_str[start_byte..].to_lowercase();
        let needle = pattern.to_lowercase();
        haystack
            .find(&needle)
            .map(|byte| start_col + haystack[..byte].chars().count())
    }
}

/// Find the last occurrence of `pattern` ending at or before `from_col`.
pub fn find_before(
    line_str: &str,
    pattern: &str,
    from_col: usize,
    case_sensitive: bool,
) -> Option<usize> {
    // An empty pattern would match at every position and loop forever.
    if pattern.is_empty() {
        return None;
    }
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
            // `abs` is a byte offset in `lowered`, not `line_str`. Counting
            // chars in `lowered[..abs]` gives the character column without
            // indexing `line_str` at a possibly-misaligned byte boundary
            // (e.g. Turkish `İ` -> `i\u{307}` changes byte length).
            last = Some(lowered[..abs].chars().count());
            // `needle` is non-empty (guaranteed above), so this always
            // advances and cannot loop forever.
            start = abs + needle.len();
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

/// Fuzzy-match workspace files by workspace-relative path
/// (case-insensitive substring), directories excluded.
///
/// Single source of truth for the fuzzy file picker: the rows rendered by the
/// picker and the path opened on `Enter` must always come from this list, in
/// the same order (depth-first, parents before children).
pub fn fuzzy_match_files(workspace: &Workspace, query: &str) -> Vec<PathBuf> {
    let q = query.to_lowercase();
    let root = workspace
        .root_dir
        .as_deref()
        .unwrap_or(std::path::Path::new(""));
    let mut out = Vec::new();
    for entry in &workspace.file_tree {
        collect_fuzzy_files(entry, root, &q, &mut out);
    }
    out
}

fn collect_fuzzy_files(entry: &FileEntry, root: &std::path::Path, q: &str, out: &mut Vec<PathBuf>) {
    let rel = entry
        .path
        .strip_prefix(root)
        .unwrap_or(&entry.path)
        .to_string_lossy()
        .to_lowercase();
    if (q.is_empty() || rel.contains(q)) && !entry.is_dir {
        out.push(entry.path.clone());
    }
    for child in &entry.children {
        collect_fuzzy_files(child, root, q, out);
    }
}
