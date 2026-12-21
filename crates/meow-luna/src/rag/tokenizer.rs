//! Code-aware tokenizer for the local hybrid RAG index.
//!
//! Splits on whitespace/punctuation, then further splits `snake_case` on `_`
//! and `camelCase` on uppercase boundaries. Lowercases everything.
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

/// Code-aware tokenizer: splits on whitespace/punctuation, then further
/// splits `snake_case` on `_` and `camelCase` on uppercase boundaries.
/// Lowercases everything. Returns lowercase tokens.
pub fn tokenize(text: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let normalized: String = text
        .chars()
        .map(|c| if is_delimiter(c) { ' ' } else { c })
        .collect();
    for raw in normalized.split_whitespace() {
        let raw = raw.trim_matches('_');
        if raw.is_empty() {
            continue;
        }
        for part in raw.split('_') {
            if part.is_empty() {
                continue;
            }
            let mut cur = String::new();
            for ch in part.chars() {
                if ch.is_uppercase() && !cur.is_empty() {
                    tokens.push(cur);
                    cur = String::new();
                }
                cur.push(ch);
            }
            if !cur.is_empty() {
                tokens.push(cur);
            }
        }
    }
    tokens.into_iter().map(|t| t.to_lowercase()).collect()
}

/// Returns `true` for characters that act as token delimiters.
fn is_delimiter(c: char) -> bool {
    matches!(
        c,
        ':' | '/'
            | '.'
            | '-'
            | '('
            | ')'
            | '{'
            | '}'
            | '['
            | ']'
            | ','
            | ';'
            | '='
            | '<'
            | '>'
            | '!'
            | '@'
            | '#'
            | '$'
            | '%'
            | '^'
            | '*'
            | '+'
            | '|'
            | '\\'
            | '"'
            | '\''
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_splits_snake_and_camel() {
        let t = tokenize("snake_case FooBar");
        assert!(t.contains(&"snake".into()));
        assert!(t.contains(&"case".into()));
        assert!(t.contains(&"foo".into()));
        assert!(t.contains(&"bar".into()));
    }

    #[test]
    fn tokenize_lowercases() {
        let t = tokenize("HTTPResponse");
        assert_eq!(t.last(), Some(&"response".to_string()));
        assert_eq!(t.len(), 5);
    }
}
