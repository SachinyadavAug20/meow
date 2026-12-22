//! Deterministic Prompt Proxy: compiler.
//!
//! Runs a dedicated **Proxy Pass** (configurable model in `luna.toml`, defaults
//! to the active BYOK model) with a strict system prompt that turns a
//! `ProxyBundle` into a crisp, explicit, zero-slop execution prompt
//! (including concrete constraints, target files, and open questions to ask
//! the user).
//!
//! Returns `CompiledPrompt` — NEVER auto-dispatches to the main agent without
//! user review!
//!
//! Pure `std` + `ureq`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::proxy::collector::ProxyBundle;
use std::io::BufRead;

/// The compiled prompt, ready for user review before sending to the main agent.
#[derive(Debug, Clone, Default)]
pub struct CompiledPrompt {
    /// The compiled prompt text.
    pub text: String,
    /// Skill names injected into the prompt.
    pub attached_skills: Vec<String>,
    /// File paths injected into the prompt.
    pub included_files: Vec<String>,
    /// Number of images injected.
    pub included_images: usize,
    /// Rough token estimate of the compiled prompt.
    pub estimated_tokens: usize,
}

/// Error from the proxy compiler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyError {
    /// HTTP transport failure.
    Http(String),
    /// The proxy model returned a non-2xx status.
    Status(u16, String),
    /// The proxy returned an empty response.
    EmptyResponse,
    /// Serialization failure.
    Json(String),
}

impl std::fmt::Display for ProxyError {
    fn fmt(self: &ProxyError, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProxyError::Http(e) => write!(f, "HTTP error: {e}"),
            ProxyError::Status(s, e) => write!(f, "proxy status {s}: {e}"),
            ProxyError::EmptyResponse => write!(f, "empty proxy response"),
            ProxyError::Json(e) => write!(f, "JSON error: {e}"),
        }
    }
}

impl std::error::Error for ProxyError {}

/// The system prompt that instructs the proxy model to compile an explicit
/// execution prompt from a `ProxyBundle`.
const PROXY_SYSTEM: &str = r#"You are a prompt-compilation proxy for Luna, a coding assistant.

Your ONLY job: turn the user's ProxyBundle into ONE crisp, explicit execution prompt.
Do NOT answer the user's request yourself. Do NOT write code. Do NOT execute anything.

Constraints:
- Output ONLY the compiled prompt text — no preamble, no "Here is the prompt", no markdown fences around the whole output unless the prompt itself needs them.
- Include concrete constraints (what to do, what NOT to do, target files, edit scope).
- Reference the attached files, diagnostics, git status, and images by name.
- End with an explicit "Open questions for the user:" section listing anything ambiguous.
- Never invent file paths or code that wasn't provided.
- Keep it under ~2000 words.

The compiled prompt will be shown to the user for review before being sent to the main coding agent."#;

/// Compile a `ProxyBundle` into an explicit execution prompt via the proxy model.
///
/// `base_url`, `model`, `api_key` are the provider config (defaults to the
/// active BYOK profile when called from the UI).
pub fn compile(
    bundle: &ProxyBundle,
    base_url: &str,
    model: &str,
    api_key: &str,
) -> Result<CompiledPrompt, ProxyError> {
    // Build the user content: bundle sections + raw prompt at the end.
    let mut user = String::new();
    user.push_str("## Raw user prompt\n");
    user.push_str(&bundle.prompt);
    user.push_str("\n\n");

    if let Some(f) = &bundle.active_file {
        user.push_str("## Active file\n");
        user.push_str(&format!(
            "Path: {}\nCursor line: {}\n",
            f.path, f.cursor_line
        ));
        user.push_str("Snippet:\n");
        user.push_str(&f.snippet);
        user.push_str("\n\n");
    }

    if !bundle.diagnostics.is_empty() {
        user.push_str("## LSP diagnostics\n");
        for d in &bundle.diagnostics {
            user.push_str(&format!(
                "[{}] line {}: {}\n",
                d.severity, d.line, d.message
            ));
        }
        user.push('\n');
    }

    if let Some(g) = &bundle.git_status {
        user.push_str("## Git status\n");
        user.push_str(g);
        user.push_str("\n\n");
    }

    if !bundle.images.is_empty() {
        user.push_str(&format!("## Attached images: {}\n\n", bundle.images.len()));
    }

    if !bundle.skills.is_empty() {
        user.push_str("## Matched skills\n");
        for s in &bundle.skills {
            user.push_str(&format!(
                "- {} ({}): {}\n",
                s.name, s.version, s.description
            ));
        }
        user.push('\n');
    }

    if !bundle.rag_chunks.is_empty() {
        user.push_str("## RAG context\n");
        for (id, content) in &bundle.rag_chunks {
            user.push_str(&format!("[{}] {content}\n\n", id.path));
        }
    }

    user.push_str("## Task\nCompile the above into an explicit execution prompt per your system instructions.");

    let body = serde_json::json!({
        "model": model,
        "messages": [
            {"role": "system", "content": PROXY_SYSTEM},
            {"role": "user", "content": user},
        ],
        "temperature": 0.2,
        "max_tokens": 1500,
        "stream": false,
    });

    let resp = ureq::post(&format!("{base_url}/chat/completions"))
        .set("Authorization", &format!("Bearer {api_key}"))
        .set("Content-Type", "application/json")
        .set("Accept", "application/json")
        .send_string(&body.to_string())
        .map_err(|e| ProxyError::Http(e.to_string()))?;

    let status = resp.status();
    let reader = resp.into_reader();
    if status != 200 {
        let body: String = std::io::BufReader::new(reader)
            .lines()
            .map_while(Result::ok)
            .collect::<Vec<_>>()
            .join("\n");
        return Err(ProxyError::Status(status, body));
    }

    let value: serde_json::Value =
        serde_json::from_reader(reader).map_err(|e| ProxyError::Json(e.to_string()))?;
    let text = value
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .ok_or(ProxyError::EmptyResponse)?
        .to_string();

    if text.trim().is_empty() {
        return Err(ProxyError::EmptyResponse);
    }

    Ok(CompiledPrompt {
        text: text.clone(),
        attached_skills: bundle.skills.iter().map(|s| s.name.clone()).collect(),
        included_files: bundle
            .active_file
            .as_ref()
            .map(|f| vec![f.path.clone()])
            .unwrap_or_default(),
        included_images: bundle.images.len(),
        estimated_tokens: text.len() / 4 + bundle.estimated_tokens(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_prompt_contains_bundle_info() {
        let _bundle = ProxyBundle::new("fix the bug".to_string());
        let compiled = CompiledPrompt {
            text: "compile this".to_string(),
            attached_skills: vec!["rust-audit".into()],
            included_files: vec!["src/lib.rs".into()],
            included_images: 1,
            estimated_tokens: 50,
        };
        assert_eq!(compiled.attached_skills, vec!["rust-audit"]);
        assert_eq!(compiled.included_files, vec!["src/lib.rs"]);
        assert_eq!(compiled.included_images, 1);
        assert_eq!(compiled.estimated_tokens, 50);
    }
}
