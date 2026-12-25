//! Errors produced by `meow-luna`.
//!
//! Raw API keys and secret material are never embedded in error messages or
//! `Debug`/`Display` output.

use std::fmt;

/// Any failure while configuring or streaming a chat completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LunaError {
    /// No API key is configured for the selected provider.
    NotConfigured { provider: String },
    /// HTTP transport failure (DNS, TLS, connect, status != 2xx).
    Http(String),
    /// SSE framing or read failure.
    Sse(String),
    /// JSON (de)serialization failure.
    Json(String),
    /// The provider returned a malformed or unsupported response.
    Protocol(String),
    /// Generation was cancelled by the user.
    Cancelled,
}

impl fmt::Display for LunaError {
    fn fmt(self: &LunaError, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LunaError::NotConfigured { provider } => {
                write!(f, "no API key configured for provider `{provider}`")
            }
            LunaError::Http(e) => write!(f, "HTTP error: {e}"),
            LunaError::Sse(e) => write!(f, "SSE error: {e}"),
            LunaError::Json(e) => write!(f, "JSON error: {e}"),
            LunaError::Protocol(e) => write!(f, "protocol error: {e}"),
            LunaError::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::error::Error for LunaError {}

impl From<ureq::Error> for LunaError {
    fn from(e: ureq::Error) -> Self {
        match e {
            ureq::Error::Status(code, resp) => http_status_error(code, resp),
            _ => LunaError::Http(e.to_string()),
        }
    }
}

impl From<serde_json::Error> for LunaError {
    fn from(e: serde_json::Error) -> LunaError {
        LunaError::Json(e.to_string())
    }
}

/// Convert a non-2xx `ureq::Error::Status` into an `LunaError::Http` that
/// surfaces the upstream error body (up to 4 KB) with any API-key query params
/// redacted, instead of dropping the body before the (now unreachable) status
/// check.
pub(crate) fn http_status_error(code: u16, resp: ureq::Response) -> LunaError {
    let body = resp.into_string().unwrap_or_default();
    let body = cap_to_kb(&body, 4 * 1024);
    let msg = extract_error_message(body);
    let msg = redact_query_secrets(&msg);
    LunaError::Http(format!("HTTP {code}: {msg}"))
}

/// Extract a human-readable error message from a provider error body.
///
/// Parses JSON and returns the `error.message` field when present (the shape
/// used by OpenAI, Anthropic-compatible, and Gemini), otherwise falls back to
/// the trimmed raw body.
fn extract_error_message(body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if let Some(msg) = value
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
        {
            return msg.to_string();
        }
        // Some providers nest the message at the top level.
        if let Some(msg) = value.get("message").and_then(|m| m.as_str()) {
            return msg.to_string();
        }
    }
    trimmed.to_string()
}

/// Cap `s` to `max_bytes` on a UTF-8 character boundary.
fn cap_to_kb(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut cut = 0usize;
    let mut acc = 0usize;
    for (i, c) in s.char_indices() {
        let b = c.len_utf8();
        if acc + b > max_bytes {
            break;
        }
        acc += b;
        cut = i + b;
    }
    &s[..cut]
}

/// Redact secret-valued query parameters (`key=`, `token=`, `password=`, etc.)
/// so API keys never leak into transport errors.
fn redact_query_secrets(s: &str) -> String {
    const SECRET_KEYS: &[&str] = &[
        "key",
        "api_key",
        "access_token",
        "refresh_token",
        "token",
        "password",
        "secret",
        "client_secret",
    ];
    let mut out = String::with_capacity(s.len());
    for (part_idx, part) in s.split('&').enumerate() {
        if part_idx > 0 {
            out.push('&');
        }
        if let Some((k, _v)) = part.split_once('=') {
            let lk = k.to_lowercase();
            if SECRET_KEYS.iter().any(|sk| lk.contains(sk)) {
                out.push_str(k);
                out.push_str("=[redacted]");
                continue;
            }
        }
        out.push_str(part);
    }
    out
}
