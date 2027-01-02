//! Pure auto-pair decision logic extracted from `view_pairs.rs` to keep that
//! file under the LOC cap.
//!
//! `pair_action`, `closer_for`, `apply_insert_pair`, `apply_skip_closer`, and
//! `handle_backspace_pair` are pure over `meow_core::Buffer` and contain no
//! `EditorView` or Vim-engine dependence.

use meow_core::{MoveDirection, Position};

/// Result of processing a potential auto-pair keystroke.
#[derive(Debug, PartialEq, Eq)]
pub enum PairAction {
    /// Insert the opener + closer and place the cursor between them
    /// (e.g. `(` → `()|`).
    InsertPair { opener: char, closer: char },
    /// Skip over an already-present closer (e.g. `)` when cursor sits before `)`).
    SkipCloser,
    /// No pair handling; fall through to a normal insert.
    None,
}

/// Matching closer for an opener.
pub fn closer_for(opener: char) -> Option<char> {
    match opener {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        _ => None,
    }
}

/// Decide the pair action for `typed` given the text immediately before and
/// after the cursor (`before`, `after`).
///
/// For quote chars (`'`, `` ` ``) we skip pairing when the char before the
/// cursor is alphanumeric — so `don't` keeps a single apostrophe instead of
/// becoming `don''t`.
pub fn pair_action(typed: char, before: &str, after: &str) -> PairAction {
    let first = after.chars().next();
    let prev_is_alphanumeric = before
        .chars()
        .next_back()
        .is_some_and(|c| c.is_alphanumeric());
    match typed {
        '"' => {
            // `"` is both opener and closer: skip over an existing `"`,
            // otherwise open a pair.
            if first == Some('"') {
                PairAction::SkipCloser
            } else {
                PairAction::InsertPair {
                    opener: '"',
                    closer: '"',
                }
            }
        }
        '\'' | '`' => {
            // A quote preceded by an alphanumeric char is an apostrophe/contract
            // (e.g. `don't`): insert it as a normal char, do not open a pair.
            if prev_is_alphanumeric {
                return PairAction::None;
            }
            if first == Some(typed) {
                PairAction::SkipCloser
            } else {
                PairAction::InsertPair {
                    opener: typed,
                    closer: typed,
                }
            }
        }
        '(' | '[' | '{' => {
            let closer = match closer_for(typed) {
                Some(closer) => closer,
                None => return PairAction::None,
            };
            // Insert a pair when the next char is whitespace, EOL (none), or
            // a closing bracket — i.e. we're not splitting an existing token.
            let should_pair = matches!(
                first,
                None | Some(' ') | Some('\t') | Some('\n') | Some(')') | Some(']') | Some('}')
            );
            if should_pair {
                PairAction::InsertPair {
                    opener: typed,
                    closer,
                }
            } else {
                PairAction::None
            }
        }
        ')' | ']' | '}' => {
            // Skip over an existing closer rather than duplicating it.
            if first == Some(typed) {
                PairAction::SkipCloser
            } else {
                PairAction::None
            }
        }
        _ => PairAction::None,
    }
}

/// Apply `InsertPair`: insert opener then closer, leaving cursor between.
pub fn apply_insert_pair(buf: &mut meow_core::Buffer, opener: char, closer: char) {
    let pos = buf.cursor_position();
    buf.begin_transaction();
    buf.insert_char(pos, opener);
    let after_opener = buf.cursor_position();
    buf.insert_char(after_opener, closer);
    // Move cursor back one char so it sits between opener and closer.
    let between = buf.char_to_pos(buf.pos_to_char(after_opener));
    buf.set_cursor_position(between);
    buf.commit_transaction();
}

/// Apply `SkipCloser`: move the cursor one char right over the existing closer.
pub fn apply_skip_closer(buf: &mut meow_core::Buffer) {
    let pos = buf.cursor_position();
    buf.set_cursor_position(buf.move_cursor(pos, MoveDirection::Right));
}

/// Handle Backspace when the cursor is immediately between an empty pair
/// (`(|)`, `[]|`, etc.): delete both characters in one keystroke.
///
/// Returns `true` when a pair was deleted (caller should skip the normal
/// DeleteBackward).
pub fn handle_backspace_pair(buf: &mut meow_core::Buffer) -> bool {
    let pos = buf.cursor_position();
    if pos.col < 1 {
        return false;
    }
    let line = match buf.line_str(pos.line) {
        Some(l) => l,
        None => return false,
    };
    let before = line.chars().nth(pos.col - 1);
    let after = line.chars().nth(pos.col);
    let is_empty_pair = matches!(
        (before, after),
        (Some('('), Some(')'))
            | (Some('['), Some(']'))
            | (Some('{'), Some('}'))
            | (Some('"'), Some('"'))
    );
    if !is_empty_pair {
        return false;
    }
    let start = buf.pos_to_char(Position {
        line: pos.line,
        col: pos.col - 1,
    });
    let end = buf.pos_to_char_inclusive(Position {
        line: pos.line,
        col: pos.col,
    });
    buf.begin_transaction();
    buf.delete_range(start, end);
    buf.commit_transaction();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_opener_inserts_before_whitespace() {
        assert_eq!(
            pair_action('(', "", " "),
            PairAction::InsertPair {
                opener: '(',
                closer: ')'
            }
        );
        assert_eq!(
            pair_action('{', "", "\t"),
            PairAction::InsertPair {
                opener: '{',
                closer: '}'
            }
        );
    }

    #[test]
    fn pair_opener_inserts_at_eol() {
        assert_eq!(
            pair_action('[', "", ""),
            PairAction::InsertPair {
                opener: '[',
                closer: ']'
            }
        );
    }

    #[test]
    fn pair_opener_splits_token_when_followed_by_non_closing() {
        assert_eq!(pair_action('(', "", "x"), PairAction::None);
        assert_eq!(
            pair_action('{', "", " "),
            PairAction::InsertPair {
                opener: '{',
                closer: '}'
            }
        );
    }

    #[test]
    fn pair_closer_skips_existing() {
        assert_eq!(pair_action(')', "", ")"), PairAction::SkipCloser);
        assert_eq!(pair_action(']', "", "]"), PairAction::SkipCloser);
        assert_eq!(pair_action('}', "", "}"), PairAction::SkipCloser);
        assert_eq!(pair_action(')', "", "x"), PairAction::None);
    }

    #[test]
    fn pair_quote_toggles() {
        assert_eq!(
            pair_action('"', "", ""),
            PairAction::InsertPair {
                opener: '"',
                closer: '"'
            }
        );
        assert_eq!(pair_action('"', "", "\""), PairAction::SkipCloser);
        assert_eq!(
            pair_action('"', "", "x"),
            PairAction::InsertPair {
                opener: '"',
                closer: '"'
            }
        );
    }

    #[test]
    fn pair_apostrophe_skips_after_alphanumeric() {
        // `don't`: the `'` is preceded by `n` → do not open a pair.
        assert_eq!(pair_action('\'', "n", "t"), PairAction::None);
        assert_eq!(pair_action('\'', "don", "t"), PairAction::None);
        // Preceded by space or start → open a pair.
        assert_eq!(
            pair_action('\'', "", "t"),
            PairAction::InsertPair {
                opener: '\'',
                closer: '\''
            }
        );
        assert_eq!(
            pair_action('\'', " ", "t"),
            PairAction::InsertPair {
                opener: '\'',
                closer: '\''
            }
        );
    }

    #[test]
    fn pair_backtick_toggles() {
        assert_eq!(
            pair_action('`', "", ""),
            PairAction::InsertPair {
                opener: '`',
                closer: '`'
            }
        );
        assert_eq!(pair_action('`', "", "`"), PairAction::SkipCloser);
    }

    #[test]
    fn non_pair_char_is_none() {
        assert_eq!(pair_action('a', "", ""), PairAction::None);
        assert_eq!(pair_action(' ', "", ""), PairAction::None);
    }

    /// Multi-byte UTF-8 after the cursor must not cause a byte-index panic
    /// when slicing the line for auto-pairs.
    #[test]
    fn pair_after_multibyte_utf8_no_panic() {
        // "é" is 2 bytes in UTF-8. Before the fix, &line[1..] would panic on
        // an invalid UTF-8 boundary. After the fix, char_indices() gives the
        // correct byte index. The test simply verifies no panic occurs.
        let _ = pair_action('(', "", "é");
        let _ = pair_action(')', "", "é");
        let _ = pair_action('"', "", "é");
        let _ = pair_action('\'', "", "é");
    }
}
