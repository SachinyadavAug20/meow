//! Matching strategies for project search: literal, whole-word, and regex.
//! All matchers operate on byte offsets within a single line and are
//! UTF-8 safe (columns are computed in characters, spans in bytes).

use std::path::PathBuf;

/// A single match span within a line: byte offsets `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchSpan {
    /// Byte offset of the match start within the line.
    pub start: usize,
    /// Byte offset (exclusive) of the match end within the line.
    pub end: usize,
}

/// How to treat the query when matching.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchMode {
    /// Literal substring match.
    Literal,
    /// Whole-word literal match (boundaries on non-word chars).
    WholeWord,
    /// Regular expression match.
    Regex,
}

/// Case sensitivity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaseSensitivity {
    #[default]
    Insensitive,
    Sensitive,
}

/// A matcher for a single query. Compiles the regex once (if regex mode).
#[derive(Debug, Clone)]
pub struct Matcher {
    mode: MatchMode,
    case: CaseSensitivity,
    query: String,
    regex: Option<regex::Regex>,
}

/// A match found in a file: absolute path, line number (0-based), and the
/// match spans on that line.
#[derive(Debug, Clone)]
pub struct LineMatch {
    pub path: PathBuf,
    /// 0-indexed line number.
    pub line_num: usize,
    /// Match spans (byte offsets within the line).
    pub spans: Vec<MatchSpan>,
    /// The line text with line endings stripped.
    pub line: String,
}

impl Matcher {
    /// Compile a new matcher. Returns an error for an invalid regex pattern.
    pub fn new(query: &str, mode: MatchMode, case: CaseSensitivity) -> Result<Self, String> {
        let regex = match mode {
            MatchMode::Regex => {
                let re = if case == CaseSensitivity::Sensitive {
                    regex::Regex::new(query)
                } else {
                    // Case-insensitive regex: prefix with `(?i)`.
                    regex::Regex::new(&format!("(?i){query}"))
                }
                .map_err(|e| format!("invalid regular expression: {e}"))?;
                Some(re)
            }
            _ => None,
        };
        Ok(Self {
            mode,
            case,
            query: query.to_string(),
            regex,
        })
    }

    /// Returns `true` if this matcher has a non-empty query.
    pub fn is_empty(&self) -> bool {
        self.query.is_empty()
    }

    /// Find all matches on a single line. Returns spans in ascending order,
    /// non-overlapping (leftmost-longest for regex).
    pub fn find_in_line(&self, line: &str) -> Vec<MatchSpan> {
        if self.query.is_empty() {
            return Vec::new();
        }
        match self.mode {
            MatchMode::Regex => self
                .regex
                .as_ref()
                .unwrap()
                .find_iter(line)
                .map(|m| MatchSpan {
                    start: m.start(),
                    end: m.end(),
                })
                .collect(),
            MatchMode::Literal => find_literal(line, &self.query, self.case),
            MatchMode::WholeWord => find_whole_word(line, &self.query, self.case),
        }
    }

    /// Replace all matches in `line` with `replacement`, returning the new
    /// line and the number of replacements made.
    pub fn replace_in_line(&self, line: &str, replacement: &str) -> (String, usize) {
        let spans = self.find_in_line(line);
        if spans.is_empty() {
            return (line.to_string(), 0);
        }
        let mut out = String::with_capacity(line.len());
        let mut last = 0;
        for span in &spans {
            out.push_str(&line[last..span.start]);
            out.push_str(replacement);
            last = span.end;
        }
        out.push_str(&line[last..]);
        (out, spans.len())
    }
}

fn find_literal(line: &str, query: &str, case: CaseSensitivity) -> Vec<MatchSpan> {
    let mut out = Vec::new();
    let mut start = 0;
    if case == CaseSensitivity::Sensitive {
        while let Some(pos) = line[start..].find(query) {
            let abs = start + pos;
            out.push(MatchSpan {
                start: abs,
                end: abs + query.len(),
            });
            start = abs + query.len();
        }
    } else {
        let line_lc = line.to_lowercase();
        let query_lc = query.to_lowercase();
        while let Some(pos) = line_lc[start..].find(&query_lc) {
            let abs = start + pos;
            out.push(MatchSpan {
                start: abs,
                end: abs + query.len(),
            });
            start = abs + query.len();
        }
    }
    out
}

fn find_whole_word(line: &str, query: &str, case: CaseSensitivity) -> Vec<MatchSpan> {
    // Whole-word: match must be bounded by non-word characters or string ends.
    let mut out = Vec::new();
    let mut start = 0;
    let line_cmp = if case == CaseSensitivity::Sensitive {
        line.to_string()
    } else {
        line.to_lowercase()
    };
    let query_cmp = if case == CaseSensitivity::Sensitive {
        query.to_string()
    } else {
        query.to_lowercase()
    };
    while let Some(pos) = line_cmp[start..].find(&query_cmp) {
        let abs = start + pos;
        let end = abs + query.len();
        let before_ok = abs == 0 || !is_word_char(line.chars().nth(abs.saturating_sub(1)));
        let after_ok = end >= line.len() || !is_word_char(line.chars().nth(end));
        if before_ok && after_ok {
            out.push(MatchSpan { start: abs, end });
        }
        start = end;
    }
    out
}

fn is_word_char(c: Option<char>) -> bool {
    match c {
        Some(c) => c.is_alphanumeric() || c == '_',
        None => false,
    }
}

/// Scan a single file's text, returning one `LineMatch` per matching line.
pub fn scan_text(
    matcher: &Matcher,
    path: PathBuf,
    text: &str,
    max_matches: usize,
) -> Vec<LineMatch> {
    if matcher.query.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<LineMatch> = Vec::new();
    for (line_num, line) in text.split('\n').enumerate() {
        let spans = matcher.find_in_line(line);
        if !spans.is_empty() {
            out.push(LineMatch {
                path: path.clone(),
                line_num,
                spans,
                line: line.to_string(),
            });
            if out.iter().map(|m| m.spans.len()).sum::<usize>() >= max_matches {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(query: &str, mode: MatchMode, case: CaseSensitivity) -> Matcher {
        Matcher::new(query, mode, case).expect("matcher should compile")
    }

    #[test]
    fn literal_finds_all_overlapping_nonoverlap() {
        let matcher = m("aa", MatchMode::Literal, CaseSensitivity::Insensitive);
        let spans = matcher.find_in_line("aaaa");
        assert_eq!(
            spans,
            vec![
                MatchSpan { start: 0, end: 2 },
                MatchSpan { start: 2, end: 4 }
            ]
        );
    }

    #[test]
    fn literal_case_insensitive() {
        let matcher = m("Foo", MatchMode::Literal, CaseSensitivity::Insensitive);
        let spans = matcher.find_in_line("FOO foo Foo");
        assert_eq!(spans.len(), 3);
    }

    #[test]
    fn whole_word_matches_boundaries() {
        let matcher = m("foo", MatchMode::WholeWord, CaseSensitivity::Insensitive);
        let spans = matcher.find_in_line("foo bar foo_ foofoo");
        // Only the leading "foo" is a whole word: "foo_" is followed by `_`
        // (a word char) and "foofoo" is not bounded.
        assert_eq!(spans, vec![MatchSpan { start: 0, end: 3 }]);
    }

    #[test]
    fn regex_matches() {
        let matcher = m(r"\d+", MatchMode::Regex, CaseSensitivity::Sensitive);
        let spans = matcher.find_in_line("a12b34c");
        assert_eq!(
            spans,
            vec![
                MatchSpan { start: 1, end: 3 },
                MatchSpan { start: 4, end: 6 }
            ]
        );
    }

    #[test]
    fn invalid_regex_is_error() {
        assert!(Matcher::new("[", MatchMode::Regex, CaseSensitivity::Sensitive).is_err());
    }

    #[test]
    fn replace_in_line_counts() {
        let matcher = m("foo", MatchMode::Literal, CaseSensitivity::Insensitive);
        let (new_line, n) = matcher.replace_in_line("Foo bar FOO", "baz");
        assert_eq!(n, 2);
        assert_eq!(new_line, "baz bar baz");
    }
}
