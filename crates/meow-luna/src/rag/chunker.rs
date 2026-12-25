//! Structure-aware document chunker for the local hybrid RAG index.
//!
//! Splits code and Markdown/Obsidian notes into semantic chunks on
//! function/module/heading boundaries, assigns deterministic chunk IDs,
//! strips YAML frontmatter while preserving `[[wikilinks]]`.
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Kind of source being chunked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChunkKind {
    #[default]
    Code,
    Markdown,
}

/// A single indexed chunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    /// Deterministic chunk id: `(path, start_line, end_line, content_hash)`.
    pub id: ChunkId,
    /// Source file path.
    pub path: String,
    /// First line (0-indexed) of the chunk in the source file.
    pub start_line: usize,
    /// Last line (0-indexed, inclusive) of the chunk in the source file.
    pub end_line: usize,
    /// Chunk text content (frontmatter stripped for Markdown).
    pub content: String,
    /// Source kind.
    pub kind: ChunkKind,
}

/// Deterministic chunk identity. Stable across runs (FNV-1a over path +
/// line range + content), so incremental re-indexing only touches modified
/// files.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkId {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub content_hash: u64,
}

impl ChunkId {
    /// Build a deterministic id from path, line range, and content.
    pub fn new(path: &str, start_line: usize, end_line: usize, content: &str) -> Self {
        Self {
            path: path.to_string(),
            start_line,
            end_line,
            content_hash: stable_hash(content),
        }
    }
}

/// FNV-1a 64-bit hash over raw bytes: stable across runs and platforms.
pub fn stable_hash_bytes(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2323;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// FNV-1a 64-bit hash of a UTF-8 string: stable across runs and platforms.
pub fn stable_hash(s: &str) -> u64 {
    stable_hash_bytes(s.as_bytes())
}

/// Split source lines into chunks. Each chunk starts at a line for which
/// `is_boundary` returns true and runs up to (but not including) the next
/// boundary line. Lines before the first boundary form a leading chunk.
fn split_on_boundaries(
    lines: &[&str],
    is_boundary: &dyn Fn(&str) -> bool,
) -> Vec<(usize, usize, String)> {
    let mut chunks: Vec<(usize, usize, String)> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if is_boundary(line) {
            if let Some(s) = start {
                chunks.push((s, i - 1, lines[s..i].join("\n")));
            } else if i > 0 {
                // First boundary: emit the preamble lines before it (imports,
                // module docs, etc.) as a leading chunk instead of dropping
                // them.
                chunks.push((0, i - 1, lines[..i].join("\n")));
            }
            start = Some(i);
        }
    }
    if let Some(s) = start {
        chunks.push((s, lines.len().saturating_sub(1), lines[s..].join("\n")));
    } else if !lines.is_empty() {
        chunks.push((0, lines.len().saturating_sub(1), lines.join("\n")));
    }
    chunks
}

/// Item-start keywords that begin a new code chunk.
fn is_code_boundary(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("fn ")
        || trimmed.starts_with("mod ")
        || trimmed.starts_with("struct ")
        || trimmed.starts_with("enum ")
        || trimmed.starts_with("impl ")
        || trimmed.starts_with("trait ")
        || trimmed.starts_with("pub fn ")
        || trimmed.starts_with("pub struct ")
        || trimmed.starts_with("pub enum ")
        || trimmed.starts_with("pub mod ")
        || trimmed.starts_with("pub trait ")
        || trimmed.starts_with("macro_rules!")
        || trimmed.starts_with("const ")
        || trimmed.starts_with("static ")
        || trimmed.starts_with("type ")
}

/// Heading boundary for Markdown/Obsidian notes (ATX headings).
fn is_md_boundary(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with('#') && (trimmed.len() == 1 || trimmed.as_bytes()[1] == b' ')
}

/// Chunk a code file into function/module/item-level chunks.
pub fn chunk_code(path: &Path, text: &str) -> Vec<Chunk> {
    let path = path.to_string_lossy().to_string();
    let lines: Vec<&str> = text.lines().collect();
    let mut chunks = Vec::new();
    for (start, end, content) in split_on_boundaries(&lines, &is_code_boundary) {
        if content.trim().is_empty() {
            continue;
        }
        chunks.push(Chunk {
            id: ChunkId::new(&path, start, end, &content),
            path: path.clone(),
            start_line: start,
            end_line: end,
            content,
            kind: ChunkKind::Code,
        });
    }
    if chunks.is_empty() && !text.trim().is_empty() {
        chunks.push(Chunk {
            id: ChunkId::new(&path, 0, lines.len().saturating_sub(1), text),
            path,
            start_line: 0,
            end_line: lines.len().saturating_sub(1),
            content: text.to_string(),
            kind: ChunkKind::Code,
        });
    }
    chunks
}

/// Strip a YAML frontmatter block (`---\n...\n---`) from the start of text.
fn strip_frontmatter(text: &str) -> &str {
    let rest = match text.strip_prefix("---\n") {
        Some(r) => r,
        None => return text,
    };
    if let Some(idx) = rest.find("\n---\n") {
        return &rest[idx + 5..];
    }
    if let Some(idx) = rest.find("\n---\r\n") {
        return &rest[idx + 6..];
    }
    // No closing delimiter: treat everything as frontmatter.
    ""
}

/// Chunk a Markdown/Obsidian note on heading boundaries. Frontmatter is
/// stripped; `[[wikilinks]]` are preserved verbatim.
pub fn chunk_markdown(path: &Path, text: &str) -> Vec<Chunk> {
    let path = path.to_string_lossy().to_string();
    let body = strip_frontmatter(text);
    let lines: Vec<&str> = body.lines().collect();
    let mut chunks = Vec::new();
    for (start, end, content) in split_on_boundaries(&lines, &is_md_boundary) {
        if content.trim().is_empty() {
            continue;
        }
        chunks.push(Chunk {
            id: ChunkId::new(&path, start, end, &content),
            path: path.clone(),
            start_line: start,
            end_line: end,
            content,
            kind: ChunkKind::Markdown,
        });
    }
    if chunks.is_empty() && !body.trim().is_empty() {
        chunks.push(Chunk {
            id: ChunkId::new(&path, 0, lines.len().saturating_sub(1), body),
            path,
            start_line: 0,
            end_line: lines.len().saturating_sub(1),
            content: body.to_string(),
            kind: ChunkKind::Markdown,
        });
    }
    chunks
}

/// Chunk text according to `kind`.
pub fn chunk(path: &Path, text: &str, kind: ChunkKind) -> Vec<Chunk> {
    match kind {
        ChunkKind::Code => chunk_code(path, text),
        ChunkKind::Markdown => chunk_markdown(path, text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_code_on_item_boundaries() {
        let src = "fn a() {}\nfn b() {}\nstruct C {}\n";
        let chunks = chunk_code(Path::new("x.rs"), src);
        assert_eq!(chunks.len(), 3);
        assert!(chunks[0].content.starts_with("fn a()"));
        assert!(chunks[1].content.starts_with("fn b()"));
        assert!(chunks[2].content.starts_with("struct C"));
    }

    #[test]
    fn chunk_ids_are_deterministic() {
        let src = "fn foo() {}\n";
        let c1 = chunk_code(Path::new("x.rs"), src)[0].id.clone();
        let c2 = chunk_code(Path::new("x.rs"), src)[0].id.clone();
        assert_eq!(c1, c2);
        assert_eq!(c1.path, "x.rs");
    }

    #[test]
    fn strips_frontmatter_and_splits_on_headings() {
        let src = "---\ntitle: hi\n---\n\n# Intro\nsome text\n# Details\nmore text\n";
        let chunks = chunk_markdown(Path::new("n.md"), src);
        assert_eq!(chunks.len(), 2);
        assert!(!chunks[0].content.contains("title: hi"));
        assert!(chunks[0].content.contains("Intro"));
        assert!(chunks[1].content.contains("Details"));
        assert!(chunks[1].content.contains("more text"));
        // wikilinks preserved.
        let src2 = "see [[WikiLink]] here\n";
        let c = chunk_markdown(Path::new("n.md"), src2)[0].content.clone();
        assert!(c.contains("[[WikiLink]]"));
    }
}
