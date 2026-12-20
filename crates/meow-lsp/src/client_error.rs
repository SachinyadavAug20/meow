//! Errors produced by the LSP client.

use std::fmt;

/// Errors produced by the LSP client.
#[derive(Debug)]
pub enum LspError {
    UnknownLanguage,
    BinaryNotFound { language: String, binary: String },
    TransportClosed,
    NoResponse,
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for LspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LspError::UnknownLanguage => write!(f, "unknown language"),
            LspError::BinaryNotFound { language, binary } => {
                write!(
                    f,
                    "no language server binary found for '{language}' (tried '{binary}')"
                )
            }
            LspError::TransportClosed => write!(f, "transport closed"),
            LspError::NoResponse => write!(f, "no response received for request"),
            LspError::Io(e) => write!(f, "io error: {e}"),
            LspError::Json(e) => write!(f, "json error: {e}"),
        }
    }
}

impl std::error::Error for LspError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LspError::Io(e) => Some(e),
            LspError::Json(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for LspError {
    fn from(e: std::io::Error) -> Self {
        LspError::Io(e)
    }
}

impl From<serde_json::Error> for LspError {
    fn from(e: serde_json::Error) -> Self {
        LspError::Json(e)
    }
}
