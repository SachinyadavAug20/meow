//! Pure-Rust inverted index with BM25 scoring and a code-aware tokenizer.
//!
//! Serializes compactly to JSON (`.meow/rag_index.json`) for instant warm
//! reload. Pure `std` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use crate::rag::chunker::ChunkId;
pub use crate::rag::tokenizer::tokenize;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Term frequencies for a token list.
fn term_freqs(tokens: &[String]) -> HashMap<String, usize> {
    let mut m: HashMap<String, usize> = HashMap::new();
    for t in tokens {
        *m.entry(t.clone()).or_insert(0) += 1;
    }
    m
}
fn unique_terms(tokens: &[String]) -> Vec<&str> {
    let mut seen: HashSet<&str> = HashSet::new();
    tokens
        .iter()
        .filter(|t| seen.insert(t.as_str()))
        .map(|t| t.as_str())
        .collect()
}

/// One indexed document: its id and tokenized content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Doc {
    pub id: ChunkId,
    pub tokens: Vec<String>,
}

/// One scored search result.
#[derive(Debug, Clone)]
pub struct BM25Result {
    pub id: ChunkId,
    pub score: f32,
}

/// BM25 inverted index.
///
/// `k1` controls term-frequency saturation; `b` controls field-length
/// normalization. Defaults `k1 = 1.5`, `b = 0.75`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BM25Index {
    docs: Vec<Doc>,
    /// Per-document term frequency maps.
    doc_terms: Vec<HashMap<String, usize>>,
    /// Term -> number of documents containing the term.
    df: HashMap<String, usize>,
    total_docs: usize,
    avgdl: f32,
    k1: f32,
    b: f32,
}

impl Default for BM25Index {
    fn default() -> Self {
        Self::new()
    }
}

impl BM25Index {
    /// Create an empty index.
    pub fn new() -> Self {
        Self {
            docs: Vec::new(),
            doc_terms: Vec::new(),
            df: HashMap::new(),
            total_docs: 0,
            avgdl: 0.0,
            k1: 1.5,
            b: 0.75,
        }
    }

    /// Number of indexed documents.
    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }

    /// Add or replace a document (keyed by id).
    pub fn add(&mut self, doc: Doc) {
        let freqs = term_freqs(&doc.tokens);
        if let Some(pos) = self.docs.iter().position(|d| d.id == doc.id) {
            self.doc_terms[pos] = freqs;
            self.docs[pos] = doc;
        } else {
            self.doc_terms.push(freqs);
            self.docs.push(doc);
        }
        self.recompute_stats();
    }

    /// Add or replace many documents in one pass, recomputing stats once so
    /// workspace indexing stays linear instead of O(N^2).
    pub fn add_all(&mut self, docs: impl IntoIterator<Item = Doc>) {
        for doc in docs {
            let freqs = term_freqs(&doc.tokens);
            if let Some(pos) = self.docs.iter().position(|d| d.id == doc.id) {
                self.doc_terms[pos] = freqs;
                self.docs[pos] = doc;
            } else {
                self.doc_terms.push(freqs);
                self.docs.push(doc);
            }
        }
        self.recompute_stats();
    }

    /// Recompute derived stats after bulk mutation. Called automatically by
    /// `add`/`add_all`; exposed for callers that mutate internals.
    pub fn finalize(&mut self) {
        self.recompute_stats();
    }

    /// Remove a document by id.
    pub fn remove(&mut self, id: &ChunkId) {
        if let Some(pos) = self.docs.iter().position(|d| d.id == *id) {
            self.docs.remove(pos);
            self.doc_terms.remove(pos);
            self.recompute_stats();
        }
    }

    fn recompute_stats(&mut self) {
        self.total_docs = self.docs.len();
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut total_len = 0usize;
        for doc in &self.docs {
            total_len += doc.tokens.len();
            for term in unique_terms(&doc.tokens) {
                *df.entry(term.to_string()).or_insert(0) += 1;
            }
        }
        self.df = df;
        self.avgdl = if self.total_docs > 0 {
            total_len as f32 / self.total_docs as f32
        } else {
            0.0
        };
    }

    /// Search for `query`, returning results ranked by BM25 score (best first).
    pub fn search(&self, query: &str, top_k: usize) -> Vec<BM25Result> {
        if self.docs.is_empty() {
            return Vec::new();
        }
        let qtokens_owned = tokenize(query);
        let qtokens: Vec<&str> = qtokens_owned.iter().map(String::as_str).collect();
        if qtokens.is_empty() {
            return Vec::new();
        }
        let mut scores: Vec<(usize, f32)> = (0..self.docs.len())
            .map(|i| (i, bm25_score(&qtokens, &self.doc_terms[i], self)))
            .filter(|(_, s)| *s > 0.0)
            .collect();
        scores.sort_by(|a, b| b.1.total_cmp(&a.1));
        scores
            .into_iter()
            .take(top_k)
            .map(|(i, score)| BM25Result {
                id: self.docs[i].id.clone(),
                score,
            })
            .collect()
    }

    /// Serialize the index to JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Deserialize an index from JSON.
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        let mut idx: Self = serde_json::from_str(s)?;
        idx.recompute_stats();
        Ok(idx)
    }

    /// Borrow the raw documents (for chunk content lookup by caller).
    pub fn docs(&self) -> &[Doc] {
        &self.docs
    }
}

/// BM25 score of `query_terms` against one document.
fn bm25_score(query_terms: &[&str], doc_terms: &HashMap<String, usize>, idx: &BM25Index) -> f32 {
    let n = idx.total_docs.max(1) as f32;
    let avgdl = idx.avgdl.max(1.0);
    let dl = doc_terms.values().sum::<usize>() as f32;
    let mut score = 0.0;
    for q in query_terms {
        let nqi = idx.df.get(*q).copied().unwrap_or(0) as f32;
        if nqi == 0.0 {
            continue;
        }
        let idf = ((n - nqi + 0.5) / (nqi + 0.5) + 1.0).ln();
        let tf = doc_terms.get(*q).copied().unwrap_or(0) as f32;
        let denom = tf + idx.k1 * (1.0 - idx.b + idx.b * dl / avgdl);
        score += idf * (tf * (idx.k1 + 1.0) / denom);
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_doc(path: &str, content: &str) -> Doc {
        let tokens = tokenize(content);
        Doc {
            id: ChunkId::new(path, 0, 0, content),
            tokens,
        }
    }

    #[test]
    fn tokenize_splits_snake_and_camel() {
        let t = tokenize("snake_case FooBar");
        assert!(t.contains(&"snake".into()));
        assert!(t.contains(&"case".into()));
        assert!(t.contains(&"foo".into()));
        assert!(t.contains(&"bar".into()));
    }

    #[test]
    fn bm25_ranks_relevant_doc_first() {
        let mut idx = BM25Index::new();
        idx.add(mk_doc("a.rs", "fn foo bar baz"));
        idx.add(mk_doc("b.rs", "quux quux quux"));
        let res = idx.search("foo", 5);
        assert!(!res.is_empty());
        assert_eq!(res[0].id.path, "a.rs");
    }

    #[test]
    fn serialize_roundtrip() {
        let mut idx = BM25Index::new();
        idx.add(mk_doc("a.rs", "hello world"));
        let json = idx.to_json().unwrap();
        let idx2 = BM25Index::from_json(&json).unwrap();
        assert_eq!(idx2.len(), 1);
        assert!(!idx2.search("hello", 5).is_empty());
    }
}
