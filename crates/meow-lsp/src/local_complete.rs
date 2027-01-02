//! Zero-LSP local completion & symbol fallback.

use std::path::PathBuf;

use crate::current_token::current_token_in_line;

use crate::types::*;

/// Extract ranked completion items from buffer words, skipping the token under
/// the cursor. Results are deduplicated and ranked: prefix match > fuzzy match
/// > cursor proximity. `kind` is inferred as `Function` when followed by `(`.
pub fn extract_buffer_words(
    text: &str,
    cursor_line: usize,
    cursor_col: usize,
    extra_texts: &[&str],
) -> Vec<LspCompletionItem> {
    let line = text.lines().nth(cursor_line).unwrap_or_default();
    let prefix = current_token_in_line(line, cursor_col);
    let mut freq: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut first_line: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    let mut consider = |tok: &str, line: usize| {
        if tok.len() < 2 || tok == prefix {
            return;
        }
        *freq.entry(tok.to_string()).or_default() += 1;
        first_line.entry(tok.to_string()).or_insert(line);
    };

    scan_identifiers(text, &mut consider);
    for (i, t) in extra_texts.iter().enumerate() {
        scan_identifiers(t, &mut |tok: &str, line: usize| consider(tok, line + i));
    }

    let mut items: Vec<(String, u32)> = freq
        .into_keys()
        .map(|label| {
            let score = score_word(&label, &prefix, first_line[&label], cursor_line);
            (label, score)
        })
        .collect();

    items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    items
        .into_iter()
        .map(|(label, _score)| {
            let (kind, insert_text) = kind_and_insert(text, &label);
            LspCompletionItem {
                label,
                detail: None,
                documentation: None,
                insert_text: Some(insert_text.clone()),
                kind,
                sort_text: None,
                filter_text: None,
                is_snippet: false,
            }
        })
        .collect()
}

// Extract crude local symbols (`fn`, `struct`, ...) for a local gd fallback.
pub fn extract_local_symbols(text: &str) -> Vec<(String, CompletionKind, LspLocation)> {
    let mut out: Vec<(String, CompletionKind, LspLocation)> = Vec::new();
    for (line_idx, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let Some((kind, name)) = symbol_kind_and_name(trimmed) else {
            continue;
        };
        let start = LspPosition {
            line: line_idx as u32,
            col: 0,
        };
        let end = LspPosition {
            line: line_idx as u32,
            col: trimmed.len() as u32,
        };
        out.push((
            name,
            kind,
            LspLocation {
                path: PathBuf::from("<local>"),
                range: LspRange { start, end },
            },
        ));
    }
    out
}

// Merge LSP-provided items with local items, falling back to local.
pub fn merge_or_fallback_completions(
    lsp_items: Option<Vec<LspCompletionItem>>,
    local_items: Vec<LspCompletionItem>,
    _prefix: &str,
) -> Vec<LspCompletionItem> {
    match lsp_items {
        Some(items) if !items.is_empty() => items,
        _ => local_items,
    }
}

fn score_word(label: &str, prefix: &str, first_line: usize, cursor_line: usize) -> u32 {
    let mut score: u32 = 0;
    let l = label.to_ascii_lowercase();
    let p = prefix.to_ascii_lowercase();
    if !p.is_empty() && l.starts_with(&p) {
        score += 1_000_000;
    } else if fuzzy_contains(&l, &p) {
        score += 100_000;
    }
    let dist = first_line.abs_diff(cursor_line).max(1);
    score += 10_000 / dist as u32;
    score
}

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

fn is_id_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn scan_identifiers<F>(text: &str, mut emit: F)
where
    F: FnMut(&str, usize),
{
    for (line_idx, line) in text.lines().enumerate() {
        let mut i = 0;
        let chars: Vec<char> = line.chars().collect();
        while i < chars.len() {
            if is_id_char(chars[i]) {
                let start = i;
                while i < chars.len() && is_id_char(chars[i]) {
                    i += 1;
                }
                let tok: String = chars[start..i].iter().collect();
                emit(&tok, line_idx);
            } else {
                i += 1;
            }
        }
    }
}

fn kind_and_insert(text: &str, label: &str) -> (CompletionKind, String) {
    let followed_by_paren = text.lines().any(|line| line.contains(&format!("{label}(")));
    let kind = if followed_by_paren {
        CompletionKind::Function
    } else {
        CompletionKind::Variable
    };
    (kind, label.to_string())
}

fn symbol_kind_and_name(line: &str) -> Option<(CompletionKind, String)> {
    let patterns: &[(&str, CompletionKind)] = &[
        ("fn ", CompletionKind::Function),
        ("func ", CompletionKind::Function),
        ("def ", CompletionKind::Function),
        ("function ", CompletionKind::Function),
        ("struct ", CompletionKind::Struct),
        ("enum ", CompletionKind::Enum),
        ("trait ", CompletionKind::Other),
        ("impl ", CompletionKind::Other),
        ("class ", CompletionKind::Struct),
        ("const ", CompletionKind::Variable),
        ("type ", CompletionKind::Other),
        ("interface ", CompletionKind::Other),
    ];
    for (prefix, kind) in patterns {
        if let Some(rest) = line.strip_prefix(prefix) {
            let name = rest.split(|c: char| !is_id_char(c)).next()?;
            if !name.is_empty() {
                return Some((*kind, name.to_string()));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_prefix_and_ranking() {
        let text = "hello_world\n helium\nhi\n";
        let items = extract_buffer_words(text, 1, 0, &[]);
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert!(labels.contains(&"hello_world".to_string()));
        assert!(labels.contains(&"helium".to_string()));
        assert!(labels.contains(&"hi".to_string()));
        assert_eq!(
            labels.len(),
            labels
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn skips_current_token_under_cursor() {
        let text = "foobar\nfoobar\n";
        let items = extract_buffer_words(text, 0, 0, &[]);
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        assert!(!labels.contains(&"foobar".to_string()));
    }

    #[test]
    fn prefix_ranking_prefix_first() {
        let text = "ap\napple\napricot\nbanana\n";
        let items = extract_buffer_words(text, 0, 0, &[]);
        let labels: Vec<String> = items.iter().map(|i| i.label.clone()).collect();
        let apple_pos = labels.iter().position(|l| l == "apple").unwrap();
        let banana_pos = labels.iter().position(|l| l == "banana").unwrap();
        assert!(apple_pos < banana_pos);
    }

    #[test]
    fn local_symbols_rust_python_js() {
        let text = "struct Foo {\n}\nfn bar() {}\ndef baz():\n    pass\nfunction qux() {\n}\n";
        let syms = extract_local_symbols(text);
        let names: Vec<String> = syms.iter().map(|(n, _, _)| n.clone()).collect();
        assert!(names.contains(&"Foo".to_string()));
        assert!(names.contains(&"bar".to_string()));
        assert!(names.contains(&"baz".to_string()));
        assert!(names.contains(&"qux".to_string()));
        assert!(syms.iter().any(|(_, k, _)| *k == CompletionKind::Struct));
        assert!(syms.iter().any(|(_, k, _)| *k == CompletionKind::Function));
    }

    #[test]
    fn merge_prefers_lsp_when_available() {
        let lsp = vec![LspCompletionItem {
            label: "lsp_item".to_string(),
            ..Default::default()
        }];
        let local = vec![LspCompletionItem {
            label: "local_item".to_string(),
            ..Default::default()
        }];
        let merged = merge_or_fallback_completions(Some(lsp), local, "");
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].label, "lsp_item");
    }

    #[test]
    fn merge_falls_back_to_local_when_lsp_empty() {
        let local = vec![LspCompletionItem {
            label: "local_item".to_string(),
            ..Default::default()
        }];
        let merged = merge_or_fallback_completions(None, local, "");
        assert_eq!(merged[0].label, "local_item");
    }

    #[test]
    fn current_token_multi_byte_does_not_panic() {
        // Multi-byte UTF-8 text must not cause char-index/byte-index mismatch
        // panics in current_token_in_line. Non-ASCII non-identifier chars (→,
        // ₹) act as token boundaries.
        let lines = ["caféLatte", "→arrow", "₹pee"];
        // caféLatte: all identifier chars → full token regardless of cursor.
        assert_eq!(current_token_in_line(lines[0], 4), "caféLatte");
        assert_eq!(current_token_in_line(lines[0], 0), "caféLatte");
        assert_eq!(current_token_in_line(lines[0], 9), "caféLatte");
        // →arrow: → is not an identifier char, so token starts at 'a'.
        assert_eq!(current_token_in_line(lines[1], 1), "arrow");
        assert_eq!(current_token_in_line(lines[1], 0), "");
        // ₹pee: ₹ is not an identifier char, so token starts at 'p'.
        assert_eq!(current_token_in_line(lines[2], 2), "pee");
        assert_eq!(current_token_in_line(lines[2], 0), "");
    }
}
