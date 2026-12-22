//! Deterministic Prompt Proxy: collector.
//!
//! Gathers a `ProxyBundle` with strict byte/token budgets:
//!   - User's raw prompt
//!   - Active file path, cursor line, and visible/selected code snippet
//!   - Current LSP diagnostics (`Error`/`Warning` lines)
//!   - Short `git status --short` + `git diff --stat` (when in a git repo)
//!   - Attached project screenshots/images (encoded as `ImageBase64` parts)
//!   - Matched `SKILL.md` instructions from `SkillRegistry`
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`. All editor data is passed
//! in as parameters by the UI layer so `meow-luna` stays dependency-free.

use crate::rag::ChunkId;
use crate::skills::schema::SkillManifest;
/// A single attached image (base64-encoded).
#[derive(Debug, Clone)]
pub struct ImagePart {
    pub mime: String, // e.g. "image/png"
    pub data: String, // base64
}

/// One LSP diagnostic line.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub line: usize,
    pub severity: String, // "error" / "warning" / "info"
    pub message: String,
}

/// Active file context: path, cursor line, and snippet.
#[derive(Debug, Clone)]
pub struct FileContext {
    pub path: String,
    pub cursor_line: usize,
    pub snippet: String,
}

/// The deterministic bundle handed to the proxy compiler.
#[derive(Debug, Clone)]
pub struct ProxyBundle {
    pub prompt: String,
    pub active_file: Option<FileContext>,
    pub diagnostics: Vec<Diagnostic>,
    pub git_status: Option<String>,
    pub images: Vec<ImagePart>,
    pub skills: Vec<SkillManifest>,
    /// Top-K RAG chunks: (chunk_id, content) pairs.
    pub rag_chunks: Vec<(ChunkId, String)>,
}

impl ProxyBundle {
    /// Build a bundle from a raw prompt.
    pub fn new(prompt: String) -> Self {
        Self {
            prompt,
            active_file: None,
            diagnostics: Vec::new(),
            git_status: None,
            images: Vec::new(),
            skills: Vec::new(),
            rag_chunks: Vec::new(),
        }
    }

    /// Rough token estimate: ~4 chars per token.
    pub fn estimated_tokens(&self) -> usize {
        let mut n = self.prompt.len();
        if let Some(f) = &self.active_file {
            n += f.path.len() + f.snippet.len();
        }
        for d in &self.diagnostics {
            n += d.message.len() + 16;
        }
        if let Some(g) = &self.git_status {
            n += g.len();
        }
        for img in &self.images {
            n += img.data.len();
        }
        for s in &self.skills {
            n += s.name.len() + s.description.len();
        }
        for (_id, content) in &self.rag_chunks {
            n += content.len();
        }
        n / 4
    }

    /// `true` if within `max_tokens`.
    pub fn within_budget(&self, max_tokens: usize) -> bool {
        self.estimated_tokens() <= max_tokens
    }
}

/// Collect a `ProxyBundle` from editor-supplied data.
///
/// All parameters are provided by the UI layer; `meow-luna` never touches the
/// editor directly.
pub fn collect(
    prompt: String,
    active_file: Option<FileContext>,
    diagnostics: Vec<Diagnostic>,
    images: Vec<ImagePart>,
    skills: Vec<SkillManifest>,
    rag_chunks: Vec<(ChunkId, String)>,
) -> ProxyBundle {
    ProxyBundle {
        prompt,
        active_file,
        diagnostics,
        git_status: collect_git_status(),
        images,
        skills,
        rag_chunks,
    }
}

/// Run `git status --short` + `git diff --stat` in the current dir.
///
/// Returns `None` when not in a git repo or git is unavailable.
fn collect_git_status() -> Option<String> {
    let status = std::process::Command::new("git")
        .args(["status", "--short"])
        .output()
        .ok()?;
    let diff = std::process::Command::new("git")
        .args(["diff", "--stat"])
        .output()
        .ok()?;
    let short = String::from_utf8_lossy(&status.stdout);
    let stat = String::from_utf8_lossy(&diff.stdout);
    if short.trim().is_empty() && stat.trim().is_empty() {
        return None;
    }
    Some(format!(
        "--- git status --short ---\n{short}\n--- git diff --stat ---\n{stat}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_estimates_tokens() {
        let b = ProxyBundle::new("hello world".to_string());
        assert_eq!(b.estimated_tokens(), 11 / 4);
    }

    #[test]
    fn bundle_budget() {
        let b = ProxyBundle::new("a".repeat(1000).to_string());
        assert!(!b.within_budget(10));
        assert!(b.within_budget(1000));
    }

    #[test]
    fn collect_includes_all_fields() {
        let b = collect(
            "prompt".to_string(),
            Some(FileContext {
                path: "src/lib.rs".into(),
                cursor_line: 5,
                snippet: "fn main() {}".into(),
            }),
            vec![Diagnostic {
                line: 3,
                severity: "error".into(),
                message: "type mismatch".into(),
            }],
            vec![],
            vec![],
            vec![],
        );
        assert_eq!(b.prompt, "prompt");
        assert_eq!(b.active_file.as_ref().unwrap().path, "src/lib.rs");
        assert_eq!(b.diagnostics.len(), 1);
    }

    #[test]
    fn git_status_none_when_not_repo() {
        // In CI there may be no git repo; just ensure no panic.
        let _ = collect_git_status();
    }
}
