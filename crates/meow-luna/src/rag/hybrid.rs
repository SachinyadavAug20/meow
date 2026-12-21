//! Hybrid retrieval: BM25 + optional embedding vector store fused with
//! Reciprocal Rank Fusion (RRF). Falls back to pure BM25 when no embedding
//! model is configured. Pure `std` + `serde`: zero `gpui`, `tokio`,
//! `rmpv`, `nvim`.

use crate::rag::bm25::{BM25Index, Doc};
use crate::rag::chunker::{Chunk, ChunkId};
use crate::rag::vector::{VectorDoc, VectorStore, embed};
use std::collections::HashMap;

/// A single hybrid search result with the chunk content for injection.
#[derive(Debug, Clone)]
pub struct Snippet {
    pub id: ChunkId,
    pub content: String,
    pub score: f32,
}

/// Hybrid index: BM25 always, vector store optional.
#[derive(Debug, Clone, Default)]
pub struct HybridIndex {
    bm25: BM25Index,
    vectors: Option<VectorStore>,
}

impl HybridIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of BM25 documents indexed.
    pub fn len(&self) -> usize {
        self.bm25.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bm25.is_empty()
    }

    /// Add a chunk to both indexes. `vector` is `None` for pure BM25.
    pub fn add(&mut self, chunk: &Chunk, vector: Option<Vec<f32>>) {
        let tokens = crate::rag::bm25::tokenize(&chunk.content);
        self.bm25.add(Doc {
            id: chunk.id.clone(),
            tokens,
        });
        if let Some(v) = vector {
            self.vectors
                .get_or_insert_with(VectorStore::new)
                .add(VectorDoc {
                    id: chunk.id.clone(),
                    vector: v,
                });
        }
    }

    /// Remove a chunk by id from both indexes.
    pub fn remove(&mut self, id: &ChunkId) {
        self.bm25.remove(id);
        if let Some(v) = self.vectors.as_mut() {
            v.remove(id);
        }
    }

    /// Search: fuse BM25 and (optional) vector scores with Reciprocal Rank
    /// Fusion, then enforce `top_k` and a character budget on returned
    /// contents (for Prompt Proxy / Chat context injection).
    pub fn search(
        &self,
        query: &str,
        top_k: usize,
        char_budget: usize,
        chunk_by_id: &impl Fn(&ChunkId) -> Option<String>,
    ) -> Vec<Snippet> {
        let bm25_results = self.bm25.search(query, top_k * 2);
        let vec_results = self
            .vectors
            .as_ref()
            .map(|v| {
                let qv = embed(query, v.dim.max(1));
                v.search(&qv, top_k * 2)
            })
            .unwrap_or_default();

        // Reciprocal Rank Fusion: score = sum(1 / (k + rank)).
        const RRF_K: f32 = 60.0;
        let mut fused: HashMap<ChunkId, f32> = HashMap::new();
        for (rank, r) in bm25_results.iter().enumerate() {
            *fused.entry(r.id.clone()).or_insert(0.0) += 1.0 / (RRF_K + rank as f32 + 1.0);
        }
        for (rank, r) in vec_results.iter().enumerate() {
            *fused.entry(r.id.clone()).or_insert(0.0) += 1.0 / (RRF_K + rank as f32 + 1.0);
        }

        let mut scored: Vec<(ChunkId, f32)> = fused.into_iter().collect();
        scored.sort_by(|a, b| {
            // Descending by score.
            if b.1 > a.1 {
                std::cmp::Ordering::Less
            } else if b.1 < a.1 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });

        let mut out: Vec<Snippet> = Vec::new();
        let mut budget = char_budget;
        for (id, score) in scored {
            if budget == 0 {
                break;
            }
            let content = match chunk_by_id(&id) {
                Some(c) => c,
                None => continue,
            };
            let take = content.len().min(budget);
            out.push(Snippet {
                id,
                content: content[..take].to_string(),
                score,
            });
            budget = budget.saturating_sub(take);
            if out.len() >= top_k {
                break;
            }
        }
        out
    }

    /// Serialize BM25 portion to JSON (vector store omitted for simplicity;
    /// it can be rebuilt from stored embeddings).
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        self.bm25.to_json()
    }

    /// Deserialize BM25 portion from JSON.
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        Ok(Self {
            bm25: BM25Index::from_json(s)?,
            vectors: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rag::chunker::{Chunk, ChunkKind};

    fn mk_chunk(path: &str, content: &str) -> Chunk {
        Chunk {
            id: ChunkId::new(path, 0, 0, content),
            path: path.into(),
            start_line: 0,
            end_line: 0,
            content: content.into(),
            kind: ChunkKind::Code,
        }
    }

    #[test]
    fn hybrid_pure_bm25_when_no_vectors() {
        let mut idx = HybridIndex::new();
        idx.add(&mk_chunk("a.rs", "fn foo bar baz"), None);
        idx.add(&mk_chunk("b.rs", "quux quux quux"), None);
        let res = idx.search("foo", 5, 1000, &|id| {
            idx.bm25
                .docs()
                .iter()
                .find(|d| &d.id == id)
                .map(|d| d.id.path.clone())
        });
        assert!(!res.is_empty());
        assert_eq!(res[0].id.path, "a.rs");
    }

    #[test]
    fn rrf_enforces_char_budget() {
        let mut idx = HybridIndex::new();
        idx.add(&mk_chunk("a.rs", "foo bar baz"), None);
        let res = idx.search("foo", 5, 5, &|_id| Some("x".repeat(100).to_string()));
        assert!(!res.is_empty());
        assert_eq!(res[0].content.len(), 5);
    }
}
