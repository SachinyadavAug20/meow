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
        LunaError::Http(e.to_string())
    }
}

impl From<serde_json::Error> for LunaError {
    fn from(e: serde_json::Error) -> Self {
        LunaError::Json(e.to_string())
    }
}
