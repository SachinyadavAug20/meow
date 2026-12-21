//! Optional embedding vector store for the local hybrid RAG index.
//!
//! Pure `std` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::rag::chunker::{ChunkId, stable_hash};
use serde::{Deserialize, Serialize};

/// A dense embedding vector for a chunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorDoc {
    pub id: ChunkId,
    pub vector: Vec<f32>,
}

/// In-memory vector store searched by cosine similarity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VectorStore {
    docs: Vec<VectorDoc>,
    pub(crate) dim: usize,
}

impl VectorStore {
    pub fn new() -> Self {
        Self {
            docs: Vec::new(),
            dim: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }

    /// Add or replace a vector doc (keyed by id).
    pub fn add(&mut self, doc: VectorDoc) {
        if self.dim == 0 {
            self.dim = doc.vector.len();
        }
        if let Some(pos) = self.docs.iter().position(|d| d.id == doc.id) {
            self.docs[pos] = doc;
        } else {
            self.docs.push(doc);
        }
    }

    /// Remove a vector doc by id.
    pub fn remove(&mut self, id: &ChunkId) {
        self.docs.retain(|d| &d.id != id);
        if self.docs.is_empty() {
            self.dim = 0;
        }
    }

    /// Search by cosine similarity against `query_vector`, best first.
    pub fn search(&self, query_vector: &[f32], top_k: usize) -> Vec<super::bm25::BM25Result> {
        if self.docs.is_empty() || query_vector.is_empty() {
            return Vec::new();
        }
        let mut scores: Vec<(usize, f32)> = (0..self.docs.len())
            .map(|i| (i, cosine_similarity(query_vector, &self.docs[i].vector)))
            .filter(|(_, s)| *s > 0.0)
            .collect();
        scores.sort_by(|a, b| {
            // Descending by score.
            if b.1 > a.1 {
                std::cmp::Ordering::Less
            } else if b.1 < a.1 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        scores
            .into_iter()
            .take(top_k)
            .map(|(i, score)| super::bm25::BM25Result {
                id: self.docs[i].id.clone(),
                score,
            })
            .collect()
    }
}

/// Cosine similarity between two vectors (0..=1).
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let (mut dot, mut na, mut nb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b.iter()) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom == 0.0 { 0.0 } else { dot / denom }
}

/// Deterministic, dependency-free embedding used when no BYOK embedding model
/// is configured. Projects text into a fixed 64-dim vector via FNV-1a over
/// character trigrams. Good enough to demonstrate RRF; replace with a real
/// model's embeddings when `luna.toml` configures one.
pub fn embed(text: &str, dim: usize) -> Vec<f32> {
    let mut v = vec![0.0f32; dim];
    let bytes = text.as_bytes();
    for w in bytes.windows(3.min(bytes.len())) {
        let h = stable_hash(std::str::from_utf8(w).unwrap_or(""));
        v[(h as usize) % dim] += 1.0;
    }
    // L2-normalize.
    let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        for x in &mut v {
            *x /= norm;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cosine_similarity_identical_is_one() {
        let v = vec![1.0, 2.0, 3.0];
        assert!((cosine_similarity(&v, &v) - 1.0).abs() < 1e-6);
    }
}
