//! Pure-Rust tab-stop parser for code snippets.
//!
//! Parses snippet bodies with tab stops (`$1`, `$2`, `${1:placeholder}`, `$0`
//! final stop, escaped `\$`) into expanded text + ordered stop byte/char
//! ranges. UTF-8 safe: every range is computed on a char boundary, and the
//! parser never panics on malformed or multi-byte input.

use std::ops::Range;

/// One resolved tab stop within a snippet's expanded text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabStop {
    /// Stop number (`1`-based). `0` is the final stop.
    pub index: u32,
    /// Placeholder text inserted at this stop (empty for bare `$N` / `$0`).
    pub placeholder: String,
    /// Byte range of the placeholder in [`SnippetTemplate::expanded`].
    pub byte_range: Range<usize>,
    /// Char range of the placeholder in [`SnippetTemplate::expanded`].
    pub char_range: Range<usize>,
}

/// A parsed snippet template: expanded text plus its ordered tab stops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnippetTemplate {
    /// The snippet body with all tab stops replaced by their placeholder text
    /// (bare `$N` / `$0` insert nothing).
    pub expanded: String,
    /// Unique stops in order of first appearance in the body.
    pub stops: Vec<TabStop>,
    /// Index into `stops` of the final `$0` stop, if any.
    pub final_stop: Option<usize>,
}

/// Parse a snippet body into a [`SnippetTemplate`].
///
/// Handles `$1`, `${1:placeholder}`, `$0`, and escaped `\$`. Stops are
/// deduplicated by number (first occurrence registers the range; later
/// occurrences still insert their placeholder text but are not re-registered).
pub fn parse_tab_stops(body: &str) -> SnippetTemplate {
    let chars: Vec<(usize, char)> = body.char_indices().collect();
    let mut expanded = String::with_capacity(body.len());
    let mut stops: Vec<TabStop> = Vec::new();
    let mut final_stop: Option<usize> = None;
    let mut seen: Vec<bool> = Vec::new();

    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i].1;
        // Escaped `$` -> literal `$`.
        if ch == '\\' && i + 1 < chars.len() && chars[i + 1].1 == '$' {
            expanded.push('$');
            i += 2;
            continue;
        }
        if ch != '$' {
            expanded.push(ch);
            i += 1;
            continue;
        }
        // ch == '$': attempt to parse a tab stop.
        let mut consumed = false;
        if i + 1 < chars.len() && chars[i + 1].1 == '{' {
            // `${N:placeholder}` or `${N}`
            if let Some((stop_idx, placeholder, next_i)) = parse_braced(&chars, i + 2) {
                let byte_start = expanded.len();
                let char_start = expanded.chars().count();
                expanded.push_str(&placeholder);
                let byte_end = expanded.len();
                let char_end = expanded.chars().count();
                register_placeholder_stop(
                    &mut stops,
                    &mut final_stop,
                    &mut seen,
                    stop_idx,
                    &placeholder,
                    byte_start..byte_end,
                    char_start..char_end,
                );
                i = next_i;
                consumed = true;
            }
        } else if i + 1 < chars.len() && chars[i + 1].1.is_ascii_digit() {
            // `$N`
            if let Some((stop_idx, next_i)) = parse_digits(&chars, i + 1) {
                let byte_start = expanded.len();
                let char_start = expanded.chars().count();
                // Bare `$N` / `$0` insert nothing.
                if stop_idx == 0 {
                    register_final_stop(
                        &mut stops,
                        &mut final_stop,
                        &mut seen,
                        stop_idx,
                        byte_start..byte_start,
                        char_start..char_start,
                    );
                } else {
                    register_placeholder_stop(
                        &mut stops,
                        &mut final_stop,
                        &mut seen,
                        stop_idx,
                        "",
                        byte_start..byte_start,
                        char_start..char_start,
                    );
                }
                i = next_i;
                consumed = true;
            }
        }
        if !consumed {
            // Lone `$` with no valid stop after it: emit literally.
            expanded.push('$');
            i += 1;
        }
    }

    SnippetTemplate {
        expanded,
        stops,
        final_stop,
    }
}

/// Parse `${...}` starting at `chars[i]` (the char right after `{`).
/// Returns `(stop_index, placeholder, index_of_char_after_closing_brace)`.
fn parse_braced(chars: &[(usize, char)], i: usize) -> Option<(u32, String, usize)> {
    // Read stop index digits.
    let (stop_idx, mut j) = read_digits(chars, i)?;
    if j >= chars.len() || chars[j].1 != ':' {
        return None;
    }
    j += 1; // skip ':'
    // Read placeholder until `}`.
    let ph_start = j;
    while j < chars.len() && chars[j].1 != '}' {
        j += 1;
    }
    if j >= chars.len() {
        return None; // no closing brace
    }
    let placeholder: String = chars[ph_start..j].iter().map(|(_, c)| *c).collect();
    Some((stop_idx, placeholder, j + 1)) // skip past `}`
}

/// Parse `$N` digits starting at `chars[i]` (the first digit). Returns
/// `(stop_index, index_of_char_after_last_digit)`.
fn parse_digits(chars: &[(usize, char)], i: usize) -> Option<(u32, usize)> {
    let (stop_idx, j) = read_digits(chars, i)?;
    Some((stop_idx, j))
}

/// Read consecutive ASCII digits starting at `chars[i]`. Returns
/// `(value, index_after_last_digit)`. Requires at least one digit.
fn read_digits(chars: &[(usize, char)], i: usize) -> Option<(u32, usize)> {
    if i >= chars.len() || !chars[i].1.is_ascii_digit() {
        return None;
    }
    let mut j = i;
    let mut val: u32 = 0;
    while j < chars.len() && chars[j].1.is_ascii_digit() {
        val = val.saturating_mul(10) + chars[j].1.to_digit(10).unwrap_or(0);
        j += 1;
    }
    Some((val, j))
}

/// Register a placeholder stop, deduped by stop number.
/// `byte_range`/`char_range` describe the placeholder's span in `expanded`.
fn register_placeholder_stop(
    stops: &mut Vec<TabStop>,
    final_stop: &mut Option<usize>,
    seen: &mut Vec<bool>,
    index: u32,
    placeholder: &str,
    byte_range: Range<usize>,
    char_range: Range<usize>,
) {
    ensure_seen(seen, index as usize);
    if seen[index as usize] {
        return; // already registered; mirrored stop
    }
    seen[index as usize] = true;
    let pos = stops.len();
    stops.push(TabStop {
        index,
        placeholder: placeholder.to_string(),
        byte_range,
        char_range,
    });
    if index == 0 {
        *final_stop = Some(pos);
    }
}

/// Register a `$0` final stop (empty placeholder).
fn register_final_stop(
    stops: &mut Vec<TabStop>,
    final_stop: &mut Option<usize>,
    seen: &mut Vec<bool>,
    index: u32,
    byte_range: Range<usize>,
    char_range: Range<usize>,
) {
    register_placeholder_stop(stops, final_stop, seen, index, "", byte_range, char_range);
}

/// Grow `seen` so index `n` is valid, returning false if already seen.
fn ensure_seen(seen: &mut Vec<bool>, n: usize) {
    if n >= seen.len() {
        seen.resize(n + 1, false);
    }
}
