//! JSON pretty-print / minify transforms.
//!
//! Pure-Rust JSON transforms built on `serde_json`. Surfaces a crisp
//! line/column error on invalid JSON without modifying the buffer.

/// Pretty-print a JSON string with 2-space indentation. Returns `Ok` with the
/// formatted text, or `Err` with a message containing the line/column when the
/// input is not valid JSON. The buffer is left unmodified on error.
pub fn pretty_print_json(input: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(input).map_err(|e| {
        format!(
            "Invalid JSON at line {}, column {}: {}",
            e.line(),
            e.column(),
            e
        )
    })?;
    serde_json::to_string_pretty(&value).map_err(|e| e.to_string())
}

/// Minify a JSON string (strip all insignificant whitespace). Returns `Ok` with
/// the minified text, or `Err` with a message containing the line/column when
/// the input is not valid JSON. The buffer is left unmodified on error.
pub fn minify_json(input: &str) -> Result<String, String> {
    let value: serde_json::Value = serde_json::from_str(input).map_err(|e| {
        format!(
            "Invalid JSON at line {}, column {}: {}",
            e.line(),
            e.column(),
            e
        )
    })?;
    serde_json::to_string(&value).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretty_print_json_valid() {
        let out = pretty_print_json(r#"{"a":1,"b":[2,3]}"#).expect("valid JSON");
        assert_eq!(out, "{\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}");
    }

    #[test]
    fn minify_json_valid() {
        let out = minify_json(
            r#"{
  "a": 1
}"#,
        )
        .expect("valid JSON");
        assert_eq!(out, r#"{"a":1}"#);
    }

    #[test]
    fn json_invalid_does_not_panic() {
        let err = pretty_print_json(r#"{"a":1,"b":}"#).unwrap_err();
        assert!(err.contains("line"));
        assert!(err.contains("column"));
        // Minify must also surface line/column without panicking.
        let err2 = minify_json(r#"{"a":1,"b":}"#).unwrap_err();
        assert!(err2.contains("line"));
    }

    #[test]
    fn json_empty_is_invalid() {
        assert!(pretty_print_json("").is_err());
        assert!(minify_json("").is_err());
    }
}
