/// Text-object targets supported by the engine.
///
/// `inner` = `i` (exclude surroundings), `outer` = `a` (include surroundings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextObjTarget {
    Word,          // w / W
    WordBig,       // W (same as word for our simplified is_word_char)
    QuoteDouble,   // "
    QuoteSingle,   // '
    QuoteBacktick, // `
    Paren,         // ( / b
    Brace,         // { / B
    Bracket,       // [
    Angle,         // <
    Paragraph,     // p
}

pub struct TextObjRange {
    /// Inclusive start char index, exclusive end char index (within a line).
    pub start: usize,
    pub end: usize,
    /// Whether the selection spans multiple lines (e.g. paragraph, braces).
    pub multiline: bool,
}

/// Resolve the inner word range at or after `col` (like `iw`). Returns the
/// range `[start, end)` of the word.
pub fn resolve_word_range(line: &str, col: usize) -> Option<TextObjRange> {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut col = col.min(n);
    // Skip to the start of a word char.
    while col < n && !is_word_char(chars[col]) {
        col += 1;
    }
    if col >= n {
        return None;
    }
    let start = col;
    while col < n && is_word_char(chars[col]) {
        col += 1;
    }
    Some(TextObjRange {
        start,
        end: col,
        multiline: false,
    })
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Resolve a single-line text object around `col` (char index) on `line`.
/// Returns `None` if no text object is found at this position.
pub fn resolve_single_line(
    line: &str,
    target: TextObjTarget,
    inner: bool,
    col: usize,
) -> Option<TextObjRange> {
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let col = col.min(n);

    let (open, close) = match target {
        TextObjTarget::QuoteDouble => ('"', '"'),
        TextObjTarget::QuoteSingle => ('\'', '\''),
        TextObjTarget::QuoteBacktick => ('`', '`'),
        TextObjTarget::Paren => ('(', ')'),
        TextObjTarget::Brace => ('{', '}'),
        TextObjTarget::Bracket => ('[', ']'),
        TextObjTarget::Angle => ('<', '>'),
        _ => return None,
    };

    // Find the surrounding pair enclosing `col`.
    let mut open_idx = None;
    let mut depth = 0isize;
    eprintln!(
        "DEBUG resolve_single_line line={:?} target={:?} inner={} col={}",
        line, target, inner, col
    );
    for (i, &c) in chars.iter().enumerate() {
        if open == close {
            // Quote-like: every occurrence toggles open/close.
            if c == open {
                if depth == 0 {
                    open_idx = Some(i);
                }
                depth += 1;
                if depth == 2 {
                    let close_idx = i;
                    let o = open_idx.unwrap();
                    if o <= col && col <= close_idx {
                        if inner {
                            return Some(TextObjRange {
                                start: o + 1,
                                end: close_idx,
                                multiline: false,
                            });
                        }
                        return Some(TextObjRange {
                            start: o,
                            end: close_idx + 1,
                            multiline: false,
                        });
                    }
                    depth = 0;
                    open_idx = None;
                }
            }
        } else {
            if c == open {
                if depth == 0 && open_idx.is_none() {
                    open_idx = Some(i);
                }
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 && open_idx.is_some() {
                    let close_idx = i;
                    let o = open_idx.unwrap();
                    if o <= col && col <= close_idx {
                        if inner {
                            return Some(TextObjRange {
                                start: o + 1,
                                end: close_idx,
                                multiline: false,
                            });
                        }
                        return Some(TextObjRange {
                            start: o,
                            end: close_idx + 1,
                            multiline: false,
                        });
                    }
                    open_idx = None;
                    depth = 0;
                }
            }
        }
    }

    // The cursor is not inside any pair: Neovim still searches for the object,
    // so scan forward from `col` for an opening delimiter and match it.
    if let Some((o, c)) = find_pair_from(col, &chars, open, close) {
        eprintln!("DEBUG resolve_single_line fallback pair=({},{})", o, c);
        if inner {
            return Some(TextObjRange {
                start: o + 1,
                end: c,
                multiline: false,
            });
        }
        return Some(TextObjRange {
            start: o,
            end: c + 1,
            multiline: false,
        });
    }
    eprintln!("DEBUG resolve_single_line NO PAIR");
    None
}

/// Scan forward from `col` for an opening delimiter and return its matching
/// pair. For quote-like delimiters (`open == close`) the closing delimiter is
/// the next occurrence; for bracketed delimiters it is found by depth counting.
fn find_pair_from(col: usize, chars: &[char], open: char, close: char) -> Option<(usize, usize)> {
    let n = chars.len();
    let mut i = col;
    while i < n {
        if chars[i] == open {
            if open == close {
                // Quote-like: opening at `i`, closing is the next occurrence.
                let mut j = i + 1;
                while j < n {
                    if chars[j] == close {
                        return Some((i, j));
                    }
                    j += 1;
                }
                return None;
            } else {
                // Bracketed: find the matching close by depth counting.
                let mut depth = 1isize;
                let mut j = i + 1;
                while j < n {
                    if chars[j] == open {
                        depth += 1;
                    } else if chars[j] == close {
                        depth -= 1;
                        if depth == 0 {
                            return Some((i, j));
                        }
                    }
                    j += 1;
                }
                return None;
            }
        }
        i += 1;
    }
    None
}
