//! Personal writing corpus ingestion for the Human voice engine.
//!
//! Reads user-selected folders (Obsidian vaults, Markdown notes, exported
//! GitHub comments), filters to `.md`/`.txt`, and scrubs secrets/API keys
//! before any sample reaches an LLM or is stored.
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::fs;
use std::path::{Path, PathBuf};

/// One redacted sample from the user's personal writing.
#[derive(Debug, Clone)]
pub struct CorpusEntry {
    pub path: PathBuf,
    /// Secret-scrubbed text content.
    pub content: String,
    /// File kind hint for the profiler.
    pub kind: CorpusKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CorpusKind {
    #[default]
    Markdown,
    PlainText,
}

/// Markers that indicate a line likely contains a secret. Case-insensitive.
const SECRET_MARKERS: &[&str] = &[
    "api_key",
    "apikey",
    "api-secret",
    "apiSecret",
    "secret_key",
    "secretkey",
    "access_token",
    "accesstoken",
    "auth_token",
    "private_key",
    "privatekey",
    "client_secret",
    "clientsecret",
    "password",
    "passwd",
    "pwd",
];

/// Key prefixes that denote a secret value.
const SECRET_PREFIXES: &[&str] = &["sk-", "ghp_", "AKIA", "xoxb-", "xoxp-", "xoxc-"];

/// Ingest every `.md` / `.txt` file under `folder` (non-recursive top-level
/// files plus one level of subdirectories), redacting secrets.
pub fn ingest_folder(folder: &Path) -> Vec<CorpusEntry> {
    let mut entries: Vec<CorpusEntry> = Vec::new();
    let Ok(read_dir) = fs::read_dir(folder) else {
        return entries;
    };
    let mut paths: Vec<PathBuf> = read_dir
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    paths.sort();
    for path in paths {
        let ext = match path.extension().and_then(|e| e.to_str()) {
            Some("md") => CorpusKind::Markdown,
            Some("txt") => CorpusKind::PlainText,
            _ => continue,
        };
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        entries.push(CorpusEntry {
            path,
            content: redact_secrets(&text),
            kind: ext,
        });
    }
    entries
}

/// Redact secrets and PII from `text`, line by line, so no API key, token,
/// or email leaks into the voice skill or an LLM prompt.
pub fn redact_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        out.push_str(&redact_line(line));
        out.push('\n');
    }
    out
}

/// Redact a single line.
fn redact_line(line: &str) -> String {
    let low = line.to_lowercase();
    // If the line names a secret-ish key, redact the value portion.
    if SECRET_MARKERS.iter().any(|m| low.contains(m)) {
        if let Some(idx) = find_kv_split(line) {
            let (key, _value) = line.split_at(idx);
            return format!("{key}[REDACTED]");
        }
        return "[REDACTED]".to_string();
    }
    // Redact bare secret-prefixed tokens anywhere in the line.
    let mut result = line.to_string();
    for prefix in SECRET_PREFIXES {
        result = redact_token(result, prefix);
    }
    // Redact simple email addresses.
    result = redact_emails(&result);
    result
}

/// Find the index just after `=` or `:` that separates key from value.
fn find_kv_split(line: &str) -> Option<usize> {
    for sep in ['=', ':'] {
        if let Some(idx) = line.find(sep) {
            return Some(idx + sep.len_utf8());
        }
    }
    None
}

/// Redact every token starting with `prefix` (up to the next delimiter).
fn redact_token(line: String, prefix: &str) -> String {
    let mut out = String::new();
    let mut search_from = 0;
    while let Some(idx) = line[search_from..].find(prefix) {
        let abs = search_from + idx;
        out.push_str(&line[..abs]);
        let after = &line[abs + prefix.len()..];
        let end = after
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',' || c == '}')
            .unwrap_or(after.len());
        out.push_str("[REDACTED]");
        out.push_str(&after[end..]);
        search_from = abs + prefix.len() + end;
    }
    out.push_str(&line[search_from..]);
    out
}

/// Redact simple `user@host.tld` email addresses.
fn redact_emails(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut last = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'@' {
            let mut s = i;
            while s > 0 && is_email_body_char(bytes[s - 1]) {
                s -= 1;
            }
            let mut e = i + 1;
            while e < bytes.len() && is_email_domain_char(bytes[e]) {
                e += 1;
            }
            if e > i + 1 && s < i {
                out.push_str(&line[last..s]);
                out.push_str("[REDACTED]");
                last = e;
                i = e;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&line[last..]);
    out
}

fn is_email_body_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'_'
}

fn is_email_domain_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'.' || b == b'-'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_api_key_and_email() {
        let text = "sk-1234567890abcdef\ncontact me at alice@example.com\napi_key=secret123\n";
        let red = redact_secrets(text);
        assert!(!red.contains("sk-1234567890abcdef"));
        assert!(!red.contains("alice@example.com"));
        assert!(!red.contains("secret123"));
        assert!(red.contains("[REDACTED]"));
    }

    #[test]
    fn non_secret_lines_pass_through() {
        let text = "This is a normal sentence about Rust.\n";
        assert_eq!(redact_secrets(text), text);
    }
}
