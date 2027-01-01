//! Pure-Rust text and case transforms.
//!
//! Zero dependencies — no `gpui`. Splits identifiers across snake_case,
//! kebab-case, camelCase, PascalCase, SCREAMING_SNAKE, and acronym boundaries
//! (`HTTPServer` → `["HTTP", "Server"]`, `parseJSONData` → `["parse", "JSON",
//! "Data"]`), then re-joins them in any of seven case modes. Also deduplicates
//! text lines while preserving first-occurrence order and original line
//! endings (`\n` vs `\r\n`).

/// Case transform modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaseTransform {
    #[default]
    Snake,
    Camel,
    Pascal,
    ScreamingSnake,
    Kebab,
    Upper,
    Lower,
}

impl CaseTransform {
    pub fn label(self) -> &'static str {
        match self {
            CaseTransform::Snake => "snake_case",
            CaseTransform::Camel => "camelCase",
            CaseTransform::Pascal => "PascalCase",
            CaseTransform::ScreamingSnake => "SCREAMING_SNAKE",
            CaseTransform::Kebab => "kebab-case",
            CaseTransform::Upper => "UPPER",
            CaseTransform::Lower => "lower",
        }
    }
}

/// Split `input` into a list of words.
///
/// Handles:
/// - `snake_case` and `kebab-case` (delimiter-separated)
/// - `camelCase` and `PascalCase` (case transitions)
/// - `SCREAMING_SNAKE` (underscore-delimited uppercase)
/// - Acronym boundaries: `HTTPServer` → `["HTTP", "Server"]`,
///   `parseJSONData` → `["parse", "JSON", "Data"]`,
///   `loadPDFFile` → `["load", "PDF", "File"]`.
pub fn split_identifier_words(input: &str) -> Vec<String> {
    let raw_segments: Vec<&str> = input
        .split(|c: char| c == '_' || c == '-' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect();

    let mut words: Vec<String> = Vec::new();
    for segment in raw_segments {
        words.extend(split_camel_boundaries(segment));
    }
    words
}

/// Split a single delimiter-free segment at camelCase / acronym boundaries.
///
/// A new word begins before an uppercase char when:
/// - the previous char is lowercase (`parseJSON` → `parse` | `JSON`), or
/// - the previous char is uppercase and the next is lowercase, ending an
///   acronym run (`HTTPServer` → `HTTP` | `Server`).
fn split_camel_boundaries(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n == 0 {
        return Vec::new();
    }

    let mut boundaries: Vec<usize> = vec![0];
    for i in 1..n {
        let prev = chars[i - 1];
        let cur = chars[i];
        let next_is_lower = chars.get(i + 1).is_some_and(|c| c.is_lowercase());
        if (cur.is_uppercase() && prev.is_lowercase())
            || (cur.is_uppercase() && prev.is_uppercase() && next_is_lower)
        {
            boundaries.push(i);
        }
    }
    boundaries.push(n);

    let mut words: Vec<String> = Vec::new();
    for win in boundaries.windows(2) {
        words.push(chars[win[0]..win[1]].iter().collect::<String>());
    }
    words
}

/// Transform `input` into `mode`, joining the split words with the
/// appropriate separator/casing. Empty input returns an empty string.
pub fn transform_case(input: &str, mode: CaseTransform) -> String {
    let words = split_identifier_words(input);
    if words.is_empty() {
        return String::new();
    }
    match mode {
        CaseTransform::Snake => words
            .iter()
            .map(|w| w.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join("_"),
        CaseTransform::ScreamingSnake => words
            .iter()
            .map(|w| w.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join("_"),
        CaseTransform::Kebab => words
            .iter()
            .map(|w| w.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join("-"),
        CaseTransform::Camel => {
            let first = words[0].to_ascii_lowercase();
            let rest: String = words.iter().skip(1).map(|w| capitalize_first(w)).collect();
            first + &rest
        }
        CaseTransform::Pascal => words.iter().map(|w| capitalize_first(w)).collect(),
        CaseTransform::Upper => words
            .iter()
            .map(|w| w.to_ascii_uppercase())
            .collect::<Vec<_>>()
            .join(" "),
        CaseTransform::Lower => words
            .iter()
            .map(|w| w.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Uppercase the first character of `w`, leave the rest unchanged.
fn capitalize_first(w: &str) -> String {
    let mut chars = w.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
    }
}

pub mod json;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_snake_case() {
        assert_eq!(
            split_identifier_words("hello_world"),
            vec!["hello", "world"]
        );
    }

    #[test]
    fn split_kebab_case() {
        assert_eq!(
            split_identifier_words("hello-world"),
            vec!["hello", "world"]
        );
    }

    #[test]
    fn split_camel_case() {
        assert_eq!(split_identifier_words("helloWorld"), vec!["hello", "World"]);
    }

    #[test]
    fn split_pascal_case() {
        assert_eq!(split_identifier_words("HelloWorld"), vec!["Hello", "World"]);
    }

    #[test]
    fn split_screaming_snake() {
        assert_eq!(
            split_identifier_words("MY_VAR_NAME"),
            vec!["MY", "VAR", "NAME"]
        );
    }

    #[test]
    fn split_acronym_http_server() {
        assert_eq!(split_identifier_words("HTTPServer"), vec!["HTTP", "Server"]);
    }

    #[test]
    fn split_parse_json_data() {
        assert_eq!(
            split_identifier_words("parseJSONData"),
            vec!["parse", "JSON", "Data"]
        );
    }

    #[test]
    fn split_load_pdf_file() {
        assert_eq!(
            split_identifier_words("loadPDFFile"),
            vec!["load", "PDF", "File"]
        );
    }

    #[test]
    fn split_mixed_delimiters() {
        assert_eq!(
            split_identifier_words("my_var-name"),
            vec!["my", "var", "name"]
        );
    }

    #[test]
    fn split_empty() {
        assert!(split_identifier_words("").is_empty());
        assert!(split_identifier_words("___").is_empty());
    }

    #[test]
    fn transform_snake() {
        assert_eq!(
            transform_case("helloWorld", CaseTransform::Snake),
            "hello_world"
        );
    }

    #[test]
    fn transform_camel() {
        assert_eq!(
            transform_case("hello_world", CaseTransform::Camel),
            "helloWorld"
        );
    }

    #[test]
    fn transform_pascal() {
        assert_eq!(
            transform_case("hello-world", CaseTransform::Pascal),
            "HelloWorld"
        );
    }

    #[test]
    fn transform_screaming_snake() {
        assert_eq!(
            transform_case("parseJSONData", CaseTransform::ScreamingSnake),
            "PARSE_JSON_DATA"
        );
    }

    #[test]
    fn transform_kebab() {
        assert_eq!(
            transform_case("HTTPServer", CaseTransform::Kebab),
            "http-server"
        );
    }

    #[test]
    fn transform_upper() {
        assert_eq!(
            transform_case("hello_world", CaseTransform::Upper),
            "HELLO WORLD"
        );
    }

    #[test]
    fn transform_lower() {
        assert_eq!(
            transform_case("HELLO_WORLD", CaseTransform::Lower),
            "hello world"
        );
    }

    #[test]
    fn transform_empty() {
        assert_eq!(transform_case("", CaseTransform::Snake), "");
    }

    #[test]
    fn split_identifier_utf8_multi_byte() {
        // "caféLatte" — 'é' is lowercase, 'L' is uppercase → camelCase boundary splits.
        assert_eq!(split_identifier_words("caféLatte"), vec!["café", "Latte"]);
        // "é_foo" — underscore is a delimiter → splits into ["é", "foo"].
        assert_eq!(split_identifier_words("é_foo"), vec!["é", "foo"]);
    }

    #[test]
    fn transform_utf8_multi_byte() {
        // "caféLatte" → snake_case stays intact.
        assert_eq!(
            transform_case("caféLatte", CaseTransform::Snake),
            "café_latte"
        );
        // "caféLatte" → camelCase.
        assert_eq!(
            transform_case("café_latte", CaseTransform::Camel),
            "caféLatte"
        );
    }
}
