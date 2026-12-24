//! Pure-Rust bracket matching for `%` motion and active-pair highlighting.
//!
//! Zero `gpui` — pure string/line analysis so it can be unit-tested directly.
//! Used by the Vim `%` motion (meow-engine) and the editor canvas pair
//! highlight (meow-ui).

/// A matched bracket pair, 0-indexed `(line, char_col)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BracketMatch {
    pub open: (usize, usize),
    pub close: (usize, usize),
}

/// Maximum number of lines to scan when searching for a match.
///
/// Guarantees sub-millisecond performance even on huge files.
pub const SCAN_WINDOW: usize = 2000;

/// Bracket characters recognized.
const OPENERS: [char; 3] = ['(', '[', '{'];
const CLOSERS: [char; 3] = [')', ']', '}'];

/// Match of an opener to its closer.
fn match_of(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        ')' => Some('('),
        ']' => Some('['),
        '}' => Some('{'),
        _ => None,
    }
}

fn is_opener(c: char) -> bool {
    OPENERS.contains(&c)
}

fn is_closer(c: char) -> bool {
    CLOSERS.contains(&c)
}

/// Find the matching bracket for the character at `(line, col)`.
///
/// Checks the character at `(line, col)` first. If it is not a bracket and
/// `col > 0`, also checks `(line, col - 1)` so highlight UX can light up the
/// bracket just to the left of the cursor.
///
/// Scans forward for opening brackets and backward for closing brackets,
/// skipping double-quoted string literals (`"..."` with `\"` escapes) and `//`
/// line comments on the same line. Capped at a 2000-line scan window.
///
/// Returns `None` when no bracket is at the position or no match is found.
pub fn find_matching_bracket(lines: &[&str], line: usize, col: usize) -> Option<BracketMatch> {
    let start_col = if col > 0 && !is_bracket_char(lines.get(line).and_then(|s| s.chars().nth(col)))
    {
        col - 1
    } else {
        col
    };
    find_match_at(lines, line, start_col)
}

/// Find a match starting from the bracket at `(line, col)` (exact position,
/// no left-shift fallback).
///
/// Used for `%` motion semantics where only the character exactly under the
/// cursor counts.
pub fn find_adjacent_bracket_match(
    lines: &[&str],
    line: usize,
    col: usize,
) -> Option<BracketMatch> {
    find_match_at(lines, line, col)
}

fn find_match_at(lines: &[&str], line: usize, col: usize) -> Option<BracketMatch> {
    let line_str = lines.get(line)?;
    let chars: Vec<char> = line_str.chars().collect();
    if col >= chars.len() {
        return None;
    }
    let start_char = chars[col];
    if !is_opener(start_char) && !is_closer(start_char) {
        return None;
    }
    let target = match_of(start_char)?;
    let forward = is_opener(start_char);

    if forward {
        scan_forward(lines, line, col, start_char, target)
    } else {
        scan_backward(lines, line, col, start_char, target)
    }
}

/// Is `c` one of the recognized brackets?
fn is_bracket_char(c: Option<char>) -> bool {
    matches!(
        c,
        Some('(') | Some('[') | Some('{') | Some(')') | Some(']') | Some('}')
    )
}

/// Scan forward from an opening bracket to find its closer.
fn scan_forward(
    lines: &[&str],
    line: usize,
    col: usize,
    opener: char,
    closer: char,
) -> Option<BracketMatch> {
    let mut depth: isize = 1;
    let end_line = (line + SCAN_WINDOW).min(lines.len().saturating_sub(1));
    for i in line..=end_line {
        let line_str = lines.get(i)?;
        let chars: Vec<char> = line_str.chars().collect();
        let start = if i == line { col + 1 } else { 0 };
        let mut j = start;
        while j < chars.len() {
            // Skip double-quoted string literals.
            if chars[j] == '"' {
                j = skip_string(chars.as_slice(), j);
                continue;
            }
            // Skip `//` line comment to end of line.
            if j + 1 < chars.len() && chars[j] == '/' && chars[j + 1] == '/' {
                break;
            }
            if chars[j] == opener {
                depth += 1;
            } else if chars[j] == closer {
                depth -= 1;
                if depth == 0 {
                    return Some(BracketMatch {
                        open: (line, col),
                        close: (i, j),
                    });
                }
            }
            j += 1;
        }
    }
    None
}

/// Strip a trailing `//` line comment from `line` (outside string literals),
/// returning the line up to (but not including) the `//`.
fn strip_line_comment(line: &str) -> &str {
    let chars: Vec<char> = line.chars().collect();
    let mut in_string = false;
    let mut i = 0;
    while i + 1 < chars.len() {
        if chars[i] == '"' {
            // Toggle string state; skip escaped quotes.
            let mut backslashes = 0;
            let mut k = i;
            while k > 0 && chars[k - 1] == '\\' {
                backslashes += 1;
                k -= 1;
            }
            if backslashes % 2 == 0 {
                in_string = !in_string;
            }
        }
        if !in_string && chars[i] == '/' && chars[i + 1] == '/' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Scan backward from a closing bracket to find its opener.
fn scan_backward(
    lines: &[&str],
    line: usize,
    col: usize,
    closer: char,
    opener: char,
) -> Option<BracketMatch> {
    let mut depth: isize = 1;
    let start_line = line.saturating_sub(SCAN_WINDOW);
    for i in (start_line..=line).rev() {
        let line_str = strip_line_comment(lines.get(i)?);
        let chars: Vec<char> = line_str.chars().collect();
        let end = if i == line {
            col.min(chars.len())
        } else {
            chars.len()
        };
        let mut j = end;
        while j > 0 {
            j -= 1;
            // Skip double-quoted string literals.
            if chars[j] == '"' {
                j = skip_string_backward(chars.as_slice(), j);
                continue;
            }
            if chars[j] == closer {
                depth += 1;
            } else if chars[j] == opener {
                depth -= 1;
                if depth == 0 {
                    return Some(BracketMatch {
                        open: (i, j),
                        close: (line, col),
                    });
                }
            }
        }
    }
    None
}

/// Skip forward past a double-quoted string literal starting at the opening
/// `"` at index `j`. Returns the index just after the closing `"`, or `chars.len()`
/// if unterminated.
fn skip_string(chars: &[char], j: usize) -> usize {
    let mut i = j + 1;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 2; // skip escaped char
            continue;
        }
        if chars[i] == '"' {
            return i + 1;
        }
        i += 1;
    }
    chars.len()
}

/// Skip backward past a double-quoted string literal whose closing `"` is at
/// index `j`. Returns the index of the opening `"`, or 0 if unterminated.
/// Counts consecutive preceding `\` so `\"` does not terminate early.
fn skip_string_backward(chars: &[char], j: usize) -> usize {
    let mut i = j.saturating_sub(1);
    while i > 0 {
        // Count consecutive backslashes before this position.
        let mut backslashes = 0;
        let mut k = i;
        while k > 0 && chars[k - 1] == '\\' {
            backslashes += 1;
            k -= 1;
        }
        // Odd number of backslashes means the `"` at `j` is escaped; skip the
        // escaped pair and keep scanning.
        if backslashes % 2 == 1 {
            i = k.saturating_sub(1);
            continue;
        }
        if chars[i] == '"' {
            return i;
        }
        i -= 1;
    }
    0
}
