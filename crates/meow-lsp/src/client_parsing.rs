//! Response parsers and UTF-16 / `char` column conversion helpers.

use crate::registry::file_uri_to_path;
use crate::types::*;

/// Convert a UTF-16 LSP column to a Rust `char` column for the given line.
pub fn utf16_col_to_char_col(line_text: &str, utf16_col: u32) -> u32 {
    utf16_to_char_col(line_text, utf16_col)
}

/// Convert a Rust `char` column to a UTF-16 LSP column for the given line.
pub fn char_col_to_utf16_col(line_text: &str, char_col: u32) -> u32 {
    char_col_to_utf16(line_text, char_col)
}

fn char_col_to_utf16(line_text: &str, char_col: u32) -> u32 {
    line_text
        .chars()
        .take(char_col as usize)
        .map(|c| c.len_utf16() as u32)
        .sum()
}

fn utf16_to_char_col(line_text: &str, utf16_col: u32) -> u32 {
    let mut units = 0u32;
    for (i, c) in line_text.chars().enumerate() {
        if units >= utf16_col {
            return i as u32;
        }
        units += c.len_utf16() as u32;
    }
    line_text.chars().count() as u32
}

// ---- response parsers ----

pub(crate) fn parse_hover(result: &serde_json::Value) -> Option<LspHover> {
    let contents = result.get("contents")?;
    let markdown = match contents.get("value") {
        Some(v) => v.as_str().map(|s| s.to_string()).unwrap_or_default(),
        None => contents.as_str().map(|s| s.to_string()).unwrap_or_default(),
    };
    let range = result.get("range").and_then(parse_lsp_range);
    Some(LspHover {
        contents_markdown: markdown,
        range,
    })
}

pub(crate) fn parse_locations(result: &serde_json::Value) -> Option<Vec<LspLocation>> {
    let arr = result.as_array()?;
    Some(
        arr.iter()
            .filter_map(|loc| {
                let uri = loc.get("uri")?.as_str()?;
                let path = file_uri_to_path(uri)?;
                let range = loc
                    .get("range")
                    .and_then(parse_lsp_range)
                    .unwrap_or(LspRange::default());
                Some(LspLocation { path, range })
            })
            .collect(),
    )
}

pub(crate) fn parse_completion(
    result: Option<&serde_json::Value>,
) -> (Vec<LspCompletionItem>, bool) {
    let arr = match result {
        Some(v) => match v.get("items").and_then(|it| it.as_array()) {
            Some(arr) => arr,
            None => return (Vec::new(), false),
        },
        None => return (Vec::new(), false),
    };
    let is_incomplete = result
        .and_then(|v| v.get("isIncomplete"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let items = arr.iter().filter_map(parse_completion_item).collect();
    (items, is_incomplete)
}

pub(crate) fn parse_completion_item(v: &serde_json::Value) -> Option<LspCompletionItem> {
    let label = v.get("label")?.as_str()?.to_string();
    let detail = v
        .get("detail")
        .and_then(|d| d.as_str().map(|s| s.to_string()));
    let documentation = v.get("documentation").and_then(|d| match d {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Object(o) => o
            .get("value")
            .and_then(|v| v.as_str().map(|s| s.to_string())),
        _ => None,
    });
    let insert_text = v
        .get("insertText")
        .and_then(|t| t.as_str().map(|s| s.to_string()));
    let is_snippet = v.get("insertTextFormat").and_then(|t| t.as_u64()) == Some(2);
    let kind = match v.get("kind").and_then(|k| k.as_u64()) {
        Some(1) => CompletionKind::Text,
        Some(2) | Some(3) => CompletionKind::Function, // method / function
        Some(4) | Some(5) | Some(6) => CompletionKind::Variable, // constructor / field / variable
        Some(7) | Some(8) | Some(9) => CompletionKind::Struct, // class / interface / module
        Some(10) => CompletionKind::Field,             // property
        Some(11) | Some(12) => CompletionKind::Variable, // unit / value
        Some(13) => CompletionKind::Enum,              // enum
        Some(14) => CompletionKind::Keyword,           // keyword
        Some(15) => CompletionKind::Snippet,           // snippet
        Some(16) | Some(17) | Some(18) | Some(19) | Some(20) | Some(21) | Some(22) | Some(23)
        | Some(24) | Some(25) => CompletionKind::Other,
        _ => CompletionKind::Other,
    };
    let sort_text = v
        .get("sortText")
        .and_then(|t| t.as_str().map(|s| s.to_string()));
    let filter_text = v
        .get("filterText")
        .and_then(|t| t.as_str().map(|s| s.to_string()));
    Some(LspCompletionItem {
        label,
        detail,
        documentation,
        insert_text,
        kind,
        sort_text,
        filter_text,
        is_snippet,
    })
}

pub(crate) fn parse_signature_help(
    result: &serde_json::Value,
) -> Option<(String, Option<u32>, Option<String>)> {
    let sigs = result.get("signatures")?.as_array()?;
    let first = sigs.first()?;
    let label = first
        .get("label")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let active_param = result
        .get("activeParameter")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);
    let docs = first.get("documentation").and_then(|d| match d {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Object(o) => o
            .get("value")
            .and_then(|v| v.as_str().map(|s| s.to_string())),
        _ => None,
    });
    Some((label, active_param, docs))
}

pub(crate) fn parse_diagnostic(v: &serde_json::Value) -> Option<LspDiagnostic> {
    let range = v.get("range").and_then(parse_lsp_range)?;
    let severity = match v.get("severity").and_then(|s| s.as_u64()) {
        Some(1) => DiagnosticSeverity::Error,
        Some(2) => DiagnosticSeverity::Warning,
        Some(3) => DiagnosticSeverity::Info,
        Some(4) => DiagnosticSeverity::Hint,
        _ => DiagnosticSeverity::Error,
    };
    let message = v
        .get("message")
        .and_then(|m| m.as_str())
        .unwrap_or("")
        .to_string();
    let source = v
        .get("source")
        .and_then(|s| s.as_str().map(|s| s.to_string()));
    let code = v
        .get("code")
        .and_then(|c| c.as_str().map(|s| s.to_string()));
    Some(LspDiagnostic {
        range,
        severity,
        message,
        source,
        code,
    })
}

pub(crate) fn parse_lsp_range(v: &serde_json::Value) -> Option<LspRange> {
    let start = v.get("start")?;
    let end = v.get("end")?;
    Some(LspRange {
        start: LspPosition {
            line: start.get("line")?.as_u64()? as u32,
            col: start.get("character")?.as_u64()? as u32,
        },
        end: LspPosition {
            line: end.get("line")?.as_u64()? as u32,
            col: end.get("character")?.as_u64()? as u32,
        },
    })
}

pub(crate) fn parse_text_edit(v: &serde_json::Value) -> Option<LspTextEdit> {
    let range = parse_lsp_range(v.get("range")?)?;
    let new_text = v.get("newText")?.as_str()?.to_string();
    Some(LspTextEdit { range, new_text })
}

pub(crate) fn parse_inlay_hints(result: &serde_json::Value) -> Option<Vec<LspInlayHint>> {
    let arr = result.as_array()?;
    Some(arr.iter().filter_map(parse_inlay_hint).collect())
}

pub(crate) fn parse_inlay_hint(v: &serde_json::Value) -> Option<LspInlayHint> {
    let range = parse_lsp_range(v.get("range")?)?;
    let label = v.get("label")?.as_str()?.to_string();
    let kind = v.get("kind").and_then(|k| k.as_u64()).map(|k| match k {
        1 => InlayHintKind::Type,
        2 => InlayHintKind::Parameter,
        3 => InlayHintKind::Text,
        4 => InlayHintKind::EndOfLine,
        _ => InlayHintKind::Text,
    });
    let text_edits = v
        .get("textEdits")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(parse_text_edit).collect())
        .unwrap_or_default();
    Some(LspInlayHint {
        range,
        label,
        kind,
        text_edits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_char_col_conversion_ascii() {
        let line = "hello world";
        assert_eq!(char_col_to_utf16_col(line, 0), 0);
        assert_eq!(char_col_to_utf16_col(line, 5), 5);
        assert_eq!(utf16_col_to_char_col(line, 5), 5);
    }

    #[test]
    fn utf16_char_col_conversion_multibyte() {
        // "ab🙂cd": 🙂 is 2 UTF-16 units, 1 char.
        let line = "ab🙂cd";
        assert_eq!(char_col_to_utf16_col(line, 3), 4);
        assert_eq!(utf16_col_to_char_col(line, 4), 3);
        assert_eq!(char_col_to_utf16_col(line, 4), 5);
        assert_eq!(utf16_col_to_char_col(line, 5), 4);
    }

    #[test]
    fn parse_completion_item_maps_kinds_and_snippet() {
        let item = serde_json::json!({
            "label": "foo",
            "kind": 3,
            "insertText": "foo()",
            "insertTextFormat": 2,
            "documentation": { "value": "a function" },
        });
        let parsed = parse_completion_item(&item).unwrap();
        assert_eq!(parsed.label, "foo");
        assert_eq!(parsed.kind, CompletionKind::Function);
        assert_eq!(parsed.insert_text, Some("foo()".to_string()));
        assert!(parsed.is_snippet);
        assert_eq!(parsed.documentation, Some("a function".to_string()));
    }

    #[test]
    fn parse_diagnostic_severity() {
        let d = serde_json::json!({
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 3}},
            "severity": 2,
            "message": "unused variable",
            "source": "pyright",
            "code": "E001",
        });
        let diag = parse_diagnostic(&d).unwrap();
        assert_eq!(diag.severity, DiagnosticSeverity::Warning);
        assert_eq!(diag.message, "unused variable");
        assert_eq!(diag.source, Some("pyright".to_string()));
        assert_eq!(diag.code, Some("E001".to_string()));
    }
}
